pub const COUNT_FAILURE: &str = "
if redis.call('EXISTS', KEYS[3], KEYS[4]) > 0 then
  return {0, 0}
end
local own = redis.call('INCR', KEYS[1])
if own == 1 then redis.call('PEXPIRE', KEYS[1], ARGV[1]) end
local total = redis.call('INCR', KEYS[2])
if total == 1 then redis.call('PEXPIRE', KEYS[2], ARGV[1]) end
redis.call('SADD', KEYS[5], ARGV[2])
redis.call('PEXPIRE', KEYS[5], ARGV[1])
return {own, total}
";

pub const EXTEND_LOCK: &str = "
if redis.call('PTTL', KEYS[1]) < tonumber(ARGV[1]) then
  redis.call('SET', KEYS[1], 1, 'PX', ARGV[1])
end
return 1
";

pub const FORGIVE_CLIENT: &str = "
redis.call('DEL', KEYS[1], KEYS[2])
redis.call('SREM', KEYS[3], ARGV[1])
return 1
";

pub const CLEAR_ACCOUNT: &str = "
for _, client in ipairs(redis.call('SMEMBERS', KEYS[1])) do
  redis.call('DEL', ARGV[1] .. client, ARGV[2] .. client)
end
redis.call('DEL', KEYS[1], KEYS[2], KEYS[3])
return 1
";
