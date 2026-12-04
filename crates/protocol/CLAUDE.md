# protocol

The contracts and traps a developer of protocol needs.

- A change to the shape of a message moves `PROTOCOL_VERSION` in the same change
  (`design@protocol@version-exchange`). The test `schema_did_not_change_under_an_unchanged_version`
  of `path@protocol@tests/reference.rs` fails on a change the generated schema shows; a change of
  a message's meaning that the schema does not show moves the version by hand, with no test to
  catch it.
