# YFSpectex

YFSpectex reads a YAML contract specification and writes a Rust integration
test file. By default it reads `sample.yml` and writes
`tests/generated_spec_tests.rs`:

```sh
cargo run -- sample.yml
cargo test --test generated_spec_tests
```

Choose another input or output path with:

```sh
cargo run -- --output tests/bank_account_spec.rs path/to/spec.yml
```

The spec must provide `module`, `target.rust_type`, `constructor.rust`, and at
least one operation. `state` and `invariants` are optional. Operation `args`,
`requires`, and `ensures` are optional; `rust_method` defaults to the operation
key. Argument order in YAML is retained when calls are generated.

Rules support identifiers, integer and boolean literals, parentheses,
`old(expr)`, unary `!` and `-`, arithmetic, comparisons, `&&`, and `||`.
Preconditions guard generated calls, so invalid inputs are skipped and no
behavior is inferred for them. Postconditions and invariants become assertions.

The first generator uses a bounded set of candidate values for integer and
boolean arguments and makes three passes through the operations. It reports an
error for other argument types. A state field is observed as `sut.<field>` by
default; set `state.<name>.observe` when the Rust API needs a getter, using
`{sut}` as the system-under-test placeholder, for example:

```yaml
state:
  balance:
    type: i64
    initial: 0
    observe: "{sut}.balance()"
```

The sample target path `my_crate::BankAccount` is illustrative; replace it
with the path exported by the crate being tested.
