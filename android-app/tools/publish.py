"""বানানো APK সাইটে পাঠায়; ফোনগুলো সেখান থেকে নিজে আপডেট হয় (services/smsDeposit/appRelease.js)।

আলাদা কোনো পাসওয়ার্ড নেই: অ্যাপের signing key দিয়েই ভার্সন ও ফাইলের ছাপে সই।
"""
import base64
import hashlib
import os
import sys
import time
import urllib.error
import urllib.request

from cryptography.hazmat.primitives import hashes
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.hazmat.primitives.serialization import pkcs12

APP = os.environ.get("APP_NAME", "sms-bridge")  # অথবা bet420 (site-app/)
URL = os.environ.get("PUBLISH_URL", "https://bet420.net/wallet-callback/sms/app-release")


def headers(key, version: int, apk: bytes) -> dict:
    sha = hashlib.sha256(apk).hexdigest()
    sig = key.sign(f"{APP}-release\n{version}\n{sha}".encode(), ec.ECDSA(hashes.SHA256()))
    return {
        "Content-Type": "application/octet-stream", "User-Agent": "sms-bridge-release/1", "X-App-Name": APP, "X-App-Version": str(version),
        "X-App-Sha256": sha, "X-App-Signature": base64.b64encode(sig).decode(),
    }


def send(request) -> str:
    try:
        with urllib.request.urlopen(request, timeout=120) as r:
            return f"{r.status} {r.read(300).decode(errors='replace')}"
    except urllib.error.HTTPError as e:
        return f"{e.code} cf={e.headers.get('cf-mitigated')} {e.read(200).decode(errors='replace')}"
    except OSError as e:
        return f"0 {type(e).__name__}"


def main(p12: str, path: str, version: int) -> None:
    with open(p12, "rb") as f:
        key = pkcs12.load_key_and_certificates(f.read(), os.environ["PASS"].encode())[0]
    with open(path, "rb") as f:
        apk = f.read()
    head = headers(key, version, apk)
    for wait in (20, 60, 0):  # ফ্রি প্ল্যানের সার্ভার ঘুমিয়ে থাকতে পারে
        out = send(urllib.request.Request(URL, data=apk, headers=head, method="POST"))
        print(out)
        if out.startswith("200 "):
            return
        if out[:1] == "4":
            break
        time.sleep(wait)
    print("::warning::নতুন অ্যাপ সাইটে যায়নি, তাই ফোনে নিজে আপডেট হবে না। সাইট নতুন কোডে লাইভ করে Run workflow দিন।")
    if os.environ.get("GITHUB_EVENT_NAME") == "workflow_dispatch":
        sys.exit(1)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], int(sys.argv[3]))
