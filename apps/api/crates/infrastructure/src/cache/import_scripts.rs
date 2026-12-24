pub const PUT_PREVIEW: &str = "
redis.call('DEL', KEYS[1])
redis.call('HSET', KEYS[1], 'token', ARGV[1], 'rows', ARGV[2])
redis.call('PEXPIRE', KEYS[1], ARGV[3])
return 1
";

pub const TAKE_PREVIEW: &str = "
if redis.call('HGET', KEYS[1], 'token') ~= ARGV[1] then
  return false
end
local rows = redis.call('HGET', KEYS[1], 'rows')
redis.call('DEL', KEYS[1])
return rows
";

pub const RESTORE_PREVIEW: &str = "
if redis.call('EXISTS', KEYS[1]) == 1 then
  return 0
end
redis.call('HSET', KEYS[1], 'token', ARGV[1], 'rows', ARGV[2])
redis.call('PEXPIRE', KEYS[1], ARGV[3])
return 1
";
