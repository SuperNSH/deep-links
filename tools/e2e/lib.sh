MARK=NSH_LINKS_E2E
WAIT_SECONDS=${WAIT_SECONDS:-180}

wait_for() {
  local want=$1 i
  for ((i = 0; i < WAIT_SECONDS; i++)); do
    read_log
    if grep -qF "$MARK failed" "$LOG"; then break; fi
    if grep -qF "$MARK $want" "$LOG"; then
      echo "ok: $want"
      return 0
    fi
    sleep 1
  done
  echo "missing: $want" >&2
  dump_log >&2
  return 1
}

once() {
  local want=$1 count
  sleep 5
  read_log
  count=$(grep -cF "$MARK $want" "$LOG" || true)
  if [ "$count" != 1 ]; then
    echo "delivered $count times: $want" >&2
    dump_log >&2
    return 1
  fi
  echo "once: $want"
}
