# protocol

The contracts and traps a developer of protocol needs.

- A change to the shape of a message moves `PROTOCOL_VERSION` in the same change
  (`design@protocol@version-exchange`); no test checks it, so check it in each such change.
