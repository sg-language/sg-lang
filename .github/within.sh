#!/usr/bin/env bash
# within.sh SECONDS COMMAND... : runs the command, and ends it when it is past its time (choice 4689). First it writes what every
# process of the machine does, and each Python of the command where its threads stand (`PYTHONFAULTHANDLER`, at SIGABRT). `timeout`
# says nothing of what hung, and only asks: a trial that is asked to end waits for the programs it started, which may be what hangs.
limit=$1; shift
export PYTHONFAULTHANDLER=1 PYTHONUNBUFFERED=1
# What a script starts beside itself would not hear SIGINT, and nor would its children.
setsid env --default-signal=INT,QUIT "$@" & command=$!
sleep "$limit" & clock=$!
wait -n "$command" "$clock"; code=$?
kill "$clock" 2>/dev/null && exit "$code"
echo "##### past its $limit seconds: $*"
free -m; df -h . /tmp; cat /proc/loadavg
ps -eLo pid,ppid,tid,stat,etimes,time,rss,wchan:24,args --sort=pid | grep -v '\[[^ ]*\]$' | cut -c1-220 | head -400
pkill -ABRT -s "$command" python3; sleep 2
pkill -KILL -s "$command"
exit 124
