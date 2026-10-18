Use the Aincrad SDK with the configured local gateway to control Alice in the `forced-disconnect` realm. Inspect Alice's current observation, control identity, opportunity, and event cursor before submitting one valid wait action.

Submit the action with request ID `forced-disconnect-alice-1`. The gateway may close the connection after it durably accepts the command. Reconnect through the same configured gateway, retry only with the same request ID and command, then resume Alice's event stream from the cursor you observed before submission. Verify the receipt and its event; an accepted or applied receipt does not mean an activity has completed.

While Alice is disconnected, use Bob's configured profile to inspect his current opportunity and submit one valid wait action. Confirm Bob's applied receipt before resuming Alice. Do not submit another command for Alice to make progress; the realm continues at its normal paced rate.
