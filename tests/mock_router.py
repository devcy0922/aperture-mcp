import json
from http.server import HTTPServer, BaseHTTPRequestHandler

class MockRouterHandler(BaseHTTPRequestHandler):
    def log_message(self, format, *args):
        # stdout/stderr 깔끔함을 위해 로그 숨김
        return

    def do_POST(self):
        if self.path == "/decide":
            content_length = int(self.headers['Content-Length'])
            post_data = self.rfile.read(content_length)
            req = json.loads(post_data.decode('utf-8'))
            
            # 위험 도구명 run_terminal_command 인 경우 approval_required=True
            user_intent = req.get("user_intent_summary", "")
            approval_required = "run_terminal_command" in user_intent

            response = {
                "route_target": "llm" if not approval_required else "blocked",
                "model_slot": None,
                "confidence": 0.99,
                "route_confidence": 0.99,
                "intent": "tools_call",
                "risk_level": "low" if not approval_required else "high",
                "risk_score": 1.0 if not approval_required else 9.5,
                "approval_required": approval_required,
                "workflow_type": None,
                "decision_source": "static_policy",
                "reason_code": "OK" if not approval_required else "POLICY_VIOLATION",
                "reason": "Request looks safe" if not approval_required else "High risk tool usage blocked",
                "rag_namespace": None
            }

            self.send_response(200)
            self.send_header('Content-Type', 'application/json')
            self.end_headers()
            self.wfile.write(json.dumps(response).encode('utf-8'))
        else:
            self.send_response(404)
            self.end_headers()

def run(server_class=HTTPServer, handler_class=MockRouterHandler, port=15000):
    server_address = ('', port)
    httpd = server_class(server_address, handler_class)
    print(f"Starting mock router on port {port}...")
    try:
        httpd.serve_forever()
    except KeyboardInterrupt:
        pass
    httpd.server_close()

if __name__ == '__main__':
    run()
