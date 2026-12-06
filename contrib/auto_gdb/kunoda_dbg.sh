#!/bin/bash
# use testnet settings,  if you need mainnet,  use ~/.kunodacore/kunodad.pid file instead
kunoda_pid=$(<~/.kunodacore/testnet3/kunodad.pid)
sudo gdb -batch -ex "source debug.gdb" kunodad ${kunoda_pid}
