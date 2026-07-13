# Aperture-MCP

Aperture-MCP는 MCP 클라이언트와 실제 MCP 서버 프로세스 사이에 배치되는 보안 프록시 래퍼입니다. 에이전트의 `tools/call` JSON-RPC 요청을 가로채고 정책 게이트웨이(/decide)에 위험도 판정을 의뢰하여, 고위험 동작을 차단하고 JSON-RPC 에러 페이로드를 클라이언트에 반환합니다.

## 시스템 아키텍처

Aperture-MCP는 stdin/stdout 기반의 MCP 서버 프로세스를 자식 프로세스로 띄워 모든 입출력 스트림을 라인 단위로 중계 및 검증합니다.

```
MCP Client ---> Aperture-MCP ---> Policy Gateway (/decide)
                    |
                    +---> Target MCP Server (Child Process)
```

## 사용법

```bash
# 타깃 MCP 서버 명령 앞에 프록시를 래퍼로 씌워 실행
aperture-mcp -- /path/to/target-mcp-server --arg1 value1
```

## 환경 변수 설정

- `GOVAIL_ROUTER_DECIDE_URL`: 도구 실행 정책을 평가할 라우터 API 주소 (기본값: `http://localhost:15000/decide`). 이전 `AEGIS_ROUTER_DECIDE_URL`도 호환을 위해 읽는다.
- `GOVAIL_BLOCK_ON_RISK`: `true`로 설정 시, `approval_required=true` 판정을 받은 요청에 대해 자식 프로세스로 전달하지 않고 즉시 JSON-RPC 에러 코드 `-32603`을 반환하고 차단. 이전 `AEGIS_BLOCK_ON_RISK`도 호환을 위해 읽는다.
