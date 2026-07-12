# mcp-guard 아키텍처

## 목적

`mcp-guard`는 MCP 도구 호출을 Zero-trust 정책 판단 흐름에 편입하기 위한 경량 게이트웨이입니다. MCP 서버를 직접 수정하지 않고, 기존 stdin/stdout MCP 서버 앞에 래퍼 프로세스로 배치합니다.

## 컴포넌트

```mermaid
flowchart TB
    subgraph client_zone["클라이언트 영역"]
        client["MCP 클라이언트"]
    end

    subgraph guard_zone["가드 레이어"]
        guard["mcp-guard"]
        parser["JSON-RPC 라인 파서"]
        decision["정책 판단 클라이언트"]
        blocker["차단 응답 생성기"]
    end

    subgraph platform_zone["Govail 플랫폼"]
        router["Govail Router /decide"]
        approvals["승인 대시보드"]
    end

    subgraph server_zone["MCP 서버 영역"]
        child["실제 MCP 서버 프로세스"]
    end

    client --> guard
    guard --> parser
    parser --> decision
    decision --> router
    router --> decision
    decision --> blocker
    blocker --> client
    parser --> child
    child --> guard
    guard --> client
    blocker -. 승인 URL .-> approvals
```

## 요청 흐름

```mermaid
sequenceDiagram
    participant C as MCP 클라이언트
    participant G as mcp-guard
    participant R as Govail Router
    participant S as 실제 MCP 서버

    C->>G: JSON-RPC 요청
    alt method == tools/call
        G->>R: /decide 호출
        R-->>G: RouteDecision
        alt approval_required && GOVAIL_BLOCK_ON_RISK
            G-->>C: JSON-RPC 에러 응답
        else 허용
            G->>S: 원본 요청 전달
            S-->>G: 원본 응답
            G-->>C: 응답 전달
        end
    else tools/call 아님
        G->>S: 원본 요청 전달
        S-->>G: 원본 응답
        G-->>C: 응답 전달
    end
```

## 신뢰 경계

- MCP 클라이언트 입력은 신뢰하지 않습니다.
- 실제 MCP 서버는 직접 노출하지 않고 `mcp-guard` 뒤에 둡니다.
- 정책 판단은 프로젝트 서버의 Govail Router를 기준으로 수행합니다.
- stdout은 MCP 프로토콜 전용 채널로 유지하고, 운영 로그는 stderr로 분리합니다.

## 현재 제약

- 라우터 장애 또는 응답 파싱 실패 시 요청은 통과됩니다.
- `tools/call` 외 JSON-RPC 메서드는 정책 판단 없이 전달됩니다.
- 승인 저장소와 실제 승인 상태 조회는 아직 연결되어 있지 않습니다.
- 승인 URL은 현재 정적 호스트명 기반으로 생성됩니다.

## 확장 방향

- fail-open과 fail-closed를 환경 변수로 선택할 수 있게 분리합니다.
- 라우터 요청에 사용자, 세션, 프로젝트, 도구별 위험 신호를 더 풍부하게 전달합니다.
- 승인 서비스와 연동하여 승인 대기, 승인 완료, 거절 상태를 추적합니다.
- OpenTelemetry trace id와 구조화 로그를 도입합니다.
- 프로젝트 서버 배포 단위를 `docker-compose.yml`로 정리합니다.
