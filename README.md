# abidec

Decode fixed-width ABI return data without a JSON-RPC client. The decoder handles uint256, int256, address, bool, and bytes32, checking padding and exact word counts.

```sh
cargo run --quiet -- uint256,address 0x000000000000000000000000000000000000000000000000000000000000002a0000000000000000000000001111111111111111111111111111111111111111
```

Output:

```text
uint256 42
address 0x1111111111111111111111111111111111111111
```

Invalid hex, unsupported types, or wrong word counts exit with status 2.
