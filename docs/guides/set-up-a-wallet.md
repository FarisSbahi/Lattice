# Set up a wallet

About 5 minutes. You end with a lat1 address and a written-down recovery phrase.

## 1. Download Lattice Wallet

Get the installer for your system from the Software section.

## 2. Check the file

Compare its SHA-256 with the one listed next to the download. If it doesn't match, delete the file.

```
certutil -hashfile LatticeWallet-0.1.0-setup.exe SHA256
```

## 3. Create a new wallet

Open the app and choose Create wallet. Your ML-DSA-65 keys are made on your device and never leave it.

## 4. Write down the recovery phrase

You get 24 words. Write them on paper, in order, and keep them offline. Anyone with these words owns the wallet.

## 5. Set a password

The password locks the wallet file on this computer. It doesn't replace the 24 words.

## 6. Copy your address

Open Receive. Your address starts with lat1. Mined and redeemed coins arrive here.
