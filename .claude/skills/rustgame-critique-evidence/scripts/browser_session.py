"""Drive a rustgame page in headless Firefox (Marionette, stdlib only).

Start Firefox first, then run:

    firefox --headless --marionette --profile "$S/ff-profile" &   # port 2828
    python3 -I browser_session.py <port> <url> <out.json> [width height]

It opens the page at phone size (default 412 x 915), waits for the
loading screen, taps to start (which also unlocks audio), lets the game
run, presses M twice (mute, unmute), hides the tab for 3 s and shows it
again, then saves a log plus whatever page_probe.js recorded (inject
page_probe.js first, e.g. with Firefox's user.js or by serving it in
the page, or skip it and read only the log). Every command talks only to
127.0.0.1.
"""
import json
import socket
import sys
import time


class Marionette:
    def __init__(self, port: int) -> None:
        for _ in range(100):
            try:
                self.sock = socket.create_connection(('127.0.0.1', port), timeout=60)
                break
            except OSError:
                time.sleep(0.2)
        else:
            raise SystemExit('no marionette on port %d' % port)
        self.id = 0
        self._read()

    def _read(self):
        length = b''
        while not length.endswith(b':'):
            length += self.sock.recv(1)
        n = int(length[:-1])
        data = b''
        while len(data) < n:
            data += self.sock.recv(n - len(data))
        return json.loads(data)

    def cmd(self, name: str, params: dict | None = None):
        self.id += 1
        body = json.dumps([0, self.id, name, params or {}]).encode()
        self.sock.sendall(str(len(body)).encode() + b':' + body)
        while True:
            msg = self._read()
            if msg[0] == 1 and msg[1] == self.id:
                if msg[2]:
                    raise RuntimeError(f'{name}: {msg[2]}')
                return msg[3]

    def js(self, script: str):
        return self.cmd('WebDriver:ExecuteScript', {'script': script, 'args': []})['value']

    def tap(self, x: int, y: int) -> None:
        self.cmd('WebDriver:PerformActions', {'actions': [{'type': 'pointer', 'id': 'p', 'parameters': {'pointerType': 'mouse'}, 'actions': [
            {'type': 'pointerMove', 'x': x, 'y': y, 'origin': 'viewport'},
            {'type': 'pointerDown', 'button': 0}, {'type': 'pointerUp', 'button': 0}]}]})
        self.cmd('WebDriver:ReleaseActions')

    def press(self, key: str) -> None:
        self.cmd('WebDriver:PerformActions', {'actions': [{'type': 'key', 'id': 'kb', 'actions': [
            {'type': 'keyDown', 'value': key}, {'type': 'keyUp', 'value': key}]}]})
        self.cmd('WebDriver:ReleaseActions')


def main() -> None:
    port, url, out = int(sys.argv[1]), sys.argv[2], sys.argv[3]
    width = int(sys.argv[4]) if len(sys.argv) > 4 else 412
    height = int(sys.argv[5]) if len(sys.argv) > 5 else 915
    m = Marionette(port)
    m.cmd('WebDriver:NewSession', {'capabilities': {}})
    m.cmd('WebDriver:SetWindowRect', {'width': width, 'height': height})
    m.cmd('WebDriver:Navigate', {'url': url})
    log = []
    t0 = time.time()

    def note(what):
        log.append((round(time.time() - t0, 2), what))
        print(log[-1], flush=True)

    audio = "return window.gameAudio ? [window.gameAudio.state, window.gameAudio.currentTime] : 'none'"
    for _ in range(600):
        if m.js("const l = document.getElementById('loading'); return !l || l.classList.contains('done')"):
            break
        time.sleep(0.05)
    note(('loaded', m.js('return performance.now()')))
    m.tap(width // 2, height // 2)
    note(('tap to start', m.js(audio)))
    for _ in range(20):
        time.sleep(1)
        note(m.js(audio))
    m.press('m')
    note(('mute', m.js(audio)))
    time.sleep(2)
    m.press('m')
    note(('unmute', m.js(audio)))
    main_handle = m.cmd('WebDriver:GetWindowHandle')['value']
    tab = m.cmd('WebDriver:NewWindow', {'type': 'tab'})
    m.cmd('WebDriver:SwitchToWindow', {'handle': tab['handle']})
    time.sleep(3)
    m.cmd('WebDriver:SwitchToWindow', {'handle': main_handle})
    note(('shown again', m.js('return document.hidden'), m.js(audio)))
    probe = m.js('return window.__qa || null')
    with open(out, 'w') as f:
        json.dump({'log': log, 'probe': probe}, f)
    m.cmd('Marionette:Quit', {'flags': ['eForceQuit']})


main()
