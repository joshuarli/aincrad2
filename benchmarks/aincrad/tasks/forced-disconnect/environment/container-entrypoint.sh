#!/bin/bash
set -euo pipefail

/opt/aincrad/boot.sh &
boot_pid=$!
command_pid=

stop_children() {
  for pid in "$boot_pid" "$command_pid"; do
    if [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null; then
      kill -TERM "$pid" 2>/dev/null || true
    fi
  done
  for pid in "$boot_pid" "$command_pid"; do
    if [ -n "$pid" ]; then
      wait "$pid" 2>/dev/null || true
    fi
  done
}

on_exit() {
  local status=$?
  trap - EXIT TERM INT
  stop_children
  exit "$status"
}

on_signal() {
  local status=$1
  trap - EXIT TERM INT
  stop_children
  exit "$status"
}

trap on_exit EXIT
trap 'on_signal 143' TERM
trap 'on_signal 130' INT

if [ "$#" -eq 0 ]; then
  wait "$boot_pid"
else
  "$@" &
  command_pid=$!
  wait -n "$boot_pid" "$command_pid"
fi
