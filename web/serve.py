"""Zero-cache static HTTP server for the Neue Hash website (supports / and /compare)."""
import http.server
import os
import socketserver
from urllib.parse import urlsplit

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


class NeueHashHandler(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=ROOT, **kwargs)

    def send_head(self):
        path = urlsplit(self.path).path
        if path in ("/", "/compare", "/compare/"):
            self.path = "/web/index.html"
        elif path in ("/favicon.svg", "/favicon.ico", "/apple-touch-icon.png"):
            self.path = "/web" + path
        elif path.startswith("/web/"):
            pass
        elif not os.path.exists(os.path.join(ROOT, path.lstrip("/"))):
            self.path = "/web/index.html"
        return super().send_head()

    def end_headers(self):
        self.send_header("Cache-Control", "no-store, no-cache, must-revalidate, max-age=0")
        self.send_header("Pragma", "no-cache")
        self.send_header("Expires", "0")
        super().end_headers()


if __name__ == "__main__":
    socketserver.TCPServer.allow_reuse_address = True
    port = int(os.environ.get("PORT", "5175"))
    with socketserver.TCPServer(("0.0.0.0", port), NeueHashHandler) as httpd:
        print(f"Serving Neue Hash on http://0.0.0.0:{port}")
        httpd.serve_forever()
