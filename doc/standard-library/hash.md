# hash

The `hash` module computes digests and extendable output with SHA-2, SHA-3, and SHAKE, written in Koji (`std/hash.kj`).

## Functions

-   `sha256(text: string) -> string`  
    The SHA-256 of the UTF-8 bytes of `text`: 64 hexadecimal digits in lower case.

-   `sha512(text: string) -> string`  
    The SHA-512 of the UTF-8 bytes of `text`: 128 hexadecimal digits in lower case.

-   `sha3256(text: string) -> string`  
    The SHA-3-256 digest of the UTF-8 bytes of `text`: 64 hexadecimal digits in lower case.

-   `sha3512(text: string) -> string`  
    The SHA-3-512 digest of the UTF-8 bytes of `text`: 128 hexadecimal digits in lower case.

-   `shake128(text: string, outputLength: int) -> string`  
    The SHAKE128 output of the UTF-8 bytes of `text`, as `outputLength` bytes in lowercase hexadecimal.

-   `shake256(text: string, outputLength: int) -> string`  
    The SHAKE256 output of the UTF-8 bytes of `text`, as `outputLength` bytes in lowercase hexadecimal.

-   `sha3256Bytes(bytes: byte[]) -> byte[]`  
    The SHA-3-256 digest of `bytes` (32 bytes).

-   `sha3512Bytes(bytes: byte[]) -> byte[]`  
    The SHA-3-512 digest of `bytes` (64 bytes).

-   `shake128Bytes(bytes: byte[], outputLength: int) -> byte[]`  
    The SHAKE128 output of `bytes` with `outputLength` bytes.

-   `shake256Bytes(bytes: byte[], outputLength: int) -> byte[]`  
    The SHAKE256 output of `bytes` with `outputLength` bytes.

## Example

```koji
import hash

print(hash.sha256('abc'))
print(hash.sha3256('abc'))
print(hash.shake256('abc', 16))
```

A digest tells whether two texts are the same without comparing them, and whether a text changed (`koji.sum` records the digests of packages). To store passwords, use a function made for them, which these hash functions are not.
