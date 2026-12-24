"""signing key: একটা পাসওয়ার্ড (ANDROID_KEYSTORE_PASSWORD) থেকে সবসময় হুবহু একই key ও certificate।

তাই key কোথাও ফাইল হিসেবে জমা, নামানো বা কপি করতে হয় না; পাসওয়ার্ড একই থাকলে আপডেটও একই key-তে সই হয়।
এই ফাইলের কোনো ধ্রুবক বদলাবেন না: বদলালে key বদলায়, আর ফোনের অ্যাপে আপডেট বসে না।
"""
import datetime
import hashlib
import os
import sys

from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.hazmat.primitives.serialization import pkcs12

ORDER = 0xFFFFFFFF00000000FFFFFFFFFFFFFFFFBCE6FAADA7179E84F3B9CAC2FC632551  # P-256


def weak(password: str) -> bool:
    return len(password) < 20 or len(set(password)) < 10


def build(password: str):
    # scrypt: অনুমান করা ধীর ও ব্যয়বহুল (প্রতিবার ২৫৬ MB)
    seed = hashlib.scrypt(password.encode(), salt=b"net.bet420.smsbridge/signing/v1", n=2**18, r=8, p=1, maxmem=2**29, dklen=48)
    key = ec.derive_private_key(int.from_bytes(seed, "big") % (ORDER - 1) + 1, ec.SECP256R1())
    name = x509.Name([x509.NameAttribute(x509.NameOID.COMMON_NAME, "SMS Bridge")])
    cert = (
        x509.CertificateBuilder().subject_name(name).issuer_name(name).public_key(key.public_key()).serial_number(1)
        .not_valid_before(datetime.datetime(2026, 1, 1)).not_valid_after(datetime.datetime(2076, 1, 1))
        .sign(key, hashes.SHA256(), ecdsa_deterministic=True)
    )
    return key, cert


def main(out: str) -> None:
    password = os.environ.get("PASS", "")
    if weak(password):
        sys.exit("::error::ANDROID_KEYSTORE_PASSWORD দুর্বল: অন্তত ২০ অক্ষরের এলোমেলো পাসওয়ার্ড দিন।")
    key, cert = build(password)
    data = pkcs12.serialize_key_and_certificates(b"smsbridge", key, cert, None, serialization.BestAvailableEncryption(password.encode()))
    with open(os.open(out, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), "wb") as f:
        f.write(data)
    print("certificate SHA-256:", cert.fingerprint(hashes.SHA256()).hex())


if __name__ == "__main__":
    main(sys.argv[1])
