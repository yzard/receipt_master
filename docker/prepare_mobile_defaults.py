"""Generate private build input, using the actual backend config and Compose port."""

import argparse
import json
import os
import sys
from pathlib import Path
from urllib.parse import urlparse

parser = argparse.ArgumentParser()
parser.add_argument('--root', type=Path, required=True)
parser.add_argument('--host', required=True)
args = parser.parse_args()
config = json.load(sys.stdin)
service = config['services']['backend_api']
port = service['ports'][0]
base = (service.get('environment', {}).get('BASE_URL') or '').rstrip('/')
endpoint = os.environ.get('RECEIPT_BACKEND_ENDPOINT') or f'http://{args.host}:{port["published"]}{base}/'
url = urlparse(endpoint)
if (
    url.scheme not in ('http', 'https')
    or not url.hostname
    or url.username
    or url.password
    or url.hostname in ('localhost', '0.0.0.0', '127.0.0.1')
):
    raise ValueError('Set RECEIPT_BACKEND_ENDPOINT to a phone-accessible HTTP(S) backend URL')
output = args.root / 'build/mobile-config/backend_defaults.json'
output.parent.mkdir(parents=True, exist_ok=True)
output.parent.chmod(0o700)
output.write_text(json.dumps({'endpoint': endpoint}) + '\n')
output.chmod(0o600)
print(f'APK backend: {endpoint}', file=sys.stderr)
