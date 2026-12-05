"""Serve a folder like GitHub Pages: gzip the wasm with Content-Encoding."""
import gzip
import http.server
import sys
from functools import partial


class Handler(http.server.SimpleHTTPRequestHandler):
    def do_GET(self) -> None:
        if not self.path.split('?')[0].endswith('.wasm'):
            super().do_GET()
            return
        path = self.translate_path(self.path.split('?')[0])
        with open(path, 'rb') as file:
            body = gzip.compress(file.read(), 6)
        self.send_response(200)
        self.send_header('Content-Type', 'application/wasm')
        self.send_header('Content-Encoding', 'gzip')
        self.send_header('Content-Length', str(len(body)))
        self.end_headers()
        self.wfile.write(body)


port, root = int(sys.argv[1]), sys.argv[2]
http.server.ThreadingHTTPServer(('127.0.0.1', port), partial(Handler, directory=root)).serve_forever()
