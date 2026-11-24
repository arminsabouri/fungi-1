@0xa7b2f1374d2697e9;

# What a client may ask of the daemon.
interface Rpc {
  # Queue a payment.
  addIntent @0 (address :Text, amountSat :UInt64) -> (id :UInt64);

  # Every queued intent, in id order.
  listIntents @1 () -> (intents :List(Intent));

  # Stop the daemon once this connection closes.
  shutdown @2 () -> ();
}

struct Intent {
  id @0 :UInt64;
  scriptPubkey @1 :Data;
  amountSat @2 :UInt64;
}
