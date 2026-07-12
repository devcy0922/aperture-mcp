# mcp-guard 프로젝트 규칙

## 프로젝트 역할
- `mcp-guard`는 MCP 클라이언트와 실제 MCP 서버 사이에 위치하는 보안 프록시이다.
- MCP `tools/call` 요청을 가로채고, Govail Router의 `/decide` 정책 판단 결과에 따라 요청을 통과 또는 차단한다.
- 고위험 도구 호출에 대해 승인 기반 차단을 제공하는 Zero-trust MCP 가드 레이어로 취급한다.

## 환경 제약
- M1 Max 워크스테이션에서는 코드 편집과 Git 작업만 수행한다.
- 서비스 실행, 통합 테스트, 장기 구동은 프로젝트 서버인 `macmini(192.168.0.5)`에서 수행한다.
- LLM 추론은 직접 호출하지 않고 프로젝트 서버를 경유하는 LiteLLM/Gateway 구조를 따른다.

## 개발 기준
- 정책 판단 연동은 `GOVAIL_ROUTER_DECIDE_URL` 환경 변수를 기준으로 구성한다.
- 위험 차단 여부는 `GOVAIL_BLOCK_ON_RISK` 환경 변수로 제어한다.
- JSON-RPC 요청/응답 호환성을 깨뜨리지 않도록 변경한다.
- 코드 주석과 문서는 한국어로 작성한다.
