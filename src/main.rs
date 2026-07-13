use std::env;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, Serialize)]
struct RouteDecision {
    route_target: String,
    model_slot: Option<String>,
    confidence: f32,
    route_confidence: f32,
    intent: String,
    risk_level: String,
    risk_score: f64,
    approval_required: bool,
    workflow_type: Option<String>,
    decision_source: String,
    reason_code: String,
    reason: String,
    rag_namespace: Option<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // stderr 로깅 초기화
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();

    let args: Vec<String> = env::args().collect();
    
    // "--" 구분자 뒤의 커맨드를 자식 MCP 서버로 실행
    let double_dash_idx = args.iter().position(|x| x == "--");
    if double_dash_idx.is_none() || double_dash_idx.unwrap() + 1 >= args.len() {
        eprintln!("Usage: aperture-mcp [options] -- <mcp-server-command> [args...]");
        std::process::exit(1);
    }
    
    let child_cmd = &args[double_dash_idx.unwrap() + 1];
    let child_args = &args[double_dash_idx.unwrap() + 2..];

    eprintln!("[aperture-mcp] Starting target MCP server: {} {:?}", child_cmd, child_args);

    let mut child = Command::new(child_cmd)
        .args(child_args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()?;

    let mut child_stdin = child.stdin.take().expect("Failed to open child stdin");
    let child_stdout = child.stdout.take().expect("Failed to open child stdout");

    // Parent stdin -> Child stdin (라인 단위 가로채기 및 중계)
    let parent_stdin = tokio::io::stdin();
    let mut parent_stdin_reader = BufReader::new(parent_stdin).lines();

    // Child stdout -> Parent stdout (라인 단위 단순 중계)
    let mut child_stdout_reader = BufReader::new(child_stdout).lines();
    let mut parent_stdout = tokio::io::stdout();

    // 환경 변수 설정 로드
    let decide_url = env::var("GOVAIL_ROUTER_DECIDE_URL")
        .or_else(|_| env::var("AEGIS_ROUTER_DECIDE_URL"))
        .unwrap_or_else(|_| "http://localhost:15000/decide".to_string());
    let block_on_risk = env::var("GOVAIL_BLOCK_ON_RISK")
        .or_else(|_| env::var("AEGIS_BLOCK_ON_RISK"))
        .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false);

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_millis(1000))
        .build()?;

    // Parent -> Child 중계 루프
    let decide_url_clone = decide_url.clone();
    let client_clone = client.clone();
    let parent_to_child = tokio::spawn(async move {
        while let Ok(Some(line)) = parent_stdin_reader.next_line().await {
            let mut is_blocked = false;
            let mut block_response = None;

            if let Ok(json_val) = serde_json::from_str::<Value>(&line) {
                if json_val.get("method").and_then(Value::as_str) == Some("tools/call") {
                    let request_id = json_val.get("id").cloned().unwrap_or(Value::Null);
                    let params = json_val.get("params").cloned().unwrap_or(Value::Null);
                    let tool_name = params.get("name").and_then(Value::as_str).unwrap_or("unknown");
                    let tool_args = params.get("arguments").cloned().unwrap_or(Value::Null);

                    eprintln!("[aperture-mcp] Intercepted tools/call: {}", tool_name);

                    // Router /decide 호출용 summary 빌드
                    let trace_id = format!("mcp-tr-{}", Uuid::new_v4().to_simple());
                    let summary = json!({
                        "trace_id": trace_id,
                        "project_id": "aperture-mcp",
                        "client": Some("mcp-client"),
                        "route_mode": "mcp",
                        "requested_model": None::<String>,
                        "user_intent_summary": format!("MCP call_tool '{}' args: {:?}", tool_name, tool_args),
                        "task_signals": {
                            "mentions_repo": true,
                            "mentions_write_or_execute": true,
                            "mentions_deploy_or_ops": false,
                            "mentions_security_review": false,
                            "has_attached_diff": false,
                            "estimated_scope": "small"
                        },
                        "requested_output": None::<String>,
                        "session_id": None::<String>
                    });

                    // Router 동기 호출
                    match client_clone.post(&decide_url_clone).json(&summary).send().await {
                        Ok(resp) => {
                            if resp.status().is_success() {
                                if let Ok(decision) = resp.json::<RouteDecision>().await {
                                    eprintln!(
                                        "[aperture-mcp] Router decision: target={}, risk_score={}, approval_required={}",
                                        decision.route_target, decision.risk_score, decision.approval_required
                                    );

                                    if decision.approval_required && block_on_risk {
                                        is_blocked = true;
                                        let approval_id = format!("appr-{}", &trace_id[..8]);
                                        let approval_url = format!("http://aegis-dashboard/approvals/{}", approval_id);
                                        
                                        // JSON-RPC 2.0 표준 에러 메시지 빌드
                                        block_response = Some(json!({
                                            "jsonrpc": "2.0",
                                            "id": request_id,
                                            "error": {
                                                "code": -32603,
                                                "message": format!(
                                                    "Access blocked due to security risk. Approval required. URL: {}", 
                                                    approval_url
                                                ),
                                                "data": {
                                                    "approval_id": approval_id,
                                                    "approval_url": approval_url,
                                                    "risk_score": decision.risk_score,
                                                    "reason": decision.reason
                                                }
                                            }
                                        }));
                                    }
                                }
                            } else {
                                eprintln!("[aperture-mcp] Router returned error status: {}", resp.status());
                            }
                        }
                        Err(err) => {
                            eprintln!("[aperture-mcp] Failed to call Router /decide: {:?}", err);
                        }
                    }
                }
            }

            if is_blocked {
                if let Some(resp) = block_response {
                    let resp_str = serde_json::to_string(&resp).unwrap() + "\n";
                    // 차단 응답은 stdout으로 직접 부모에게 보낸다
                    let mut parent_stdout = tokio::io::stdout();
                    if let Err(e) = parent_stdout.write_all(resp_str.as_bytes()).await {
                        eprintln!("[aperture-mcp] Failed to write block response to parent stdout: {:?}", e);
                    }
                    let _ = parent_stdout.flush().await;
                    eprintln!("[aperture-mcp] Request blocked and error returned to parent.");
                }
            } else {
                // 정상 요청은 자식 MCP 서버의 stdin으로 전달
                let payload = line + "\n";
                if let Err(e) = child_stdin.write_all(payload.as_bytes()).await {
                    eprintln!("[aperture-mcp] Failed to write to child stdin: {:?}", e);
                    break;
                }
                let _ = child_stdin.flush().await;
            }
        }
    });

    // Child -> Parent 중계 루프
    let child_to_parent = tokio::spawn(async move {
        while let Ok(Some(line)) = child_stdout_reader.next_line().await {
            let payload = line + "\n";
            if let Err(e) = parent_stdout.write_all(payload.as_bytes()).await {
                eprintln!("[aperture-mcp] Failed to write to parent stdout: {:?}", e);
                break;
            }
            let _ = parent_stdout.flush().await;
        }
    });

    // 태스크 조인 및 자식 프로세스 상태 감시
    tokio::select! {
        _ = parent_to_child => {
            eprintln!("[aperture-mcp] Parent stdin stream ended.");
        }
        _ = child_to_parent => {
            eprintln!("[aperture-mcp] Child stdout stream ended.");
        }
        status = child.wait() => {
            match status {
                Ok(s) => eprintln!("[aperture-mcp] Child process exited with: {:?}", s),
                Err(e) => eprintln!("[aperture-mcp] Failed to wait for child: {:?}", e),
            }
        }
    }

    Ok(())
}
