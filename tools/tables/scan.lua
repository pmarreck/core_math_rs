-- Finding the table constants of the crate: every `const NAME: [..; N]` (or
-- `static`) in src, at any indentation. A table the manifest neither
-- generates nor exempts is an error (see generate.lua), so that a table
-- added by hand cannot escape the check.

local M = {}

-- find(crate, files): {[relative file] = {NAME, ...}} for the array
-- constants of the listed Rust files.
function M.find(crate, files)
  local found = {}
  for _, path in ipairs(files) do
    local file = assert(io.open(crate .. "/" .. path, "rb"))
    for line in file:lines() do
      local name = line:match("^%s*pub%b()%s+const%s+([%u%d_]+)%s*:%s*&?%[")
        or line:match("^%s*pub%s+const%s+([%u%d_]+)%s*:%s*&?%[")
        or line:match("^%s*const%s+([%u%d_]+)%s*:%s*&?%[")
        or line:match("^%s*pub%b()%s+static%s+([%u%d_]+)%s*:%s*&?%[")
        or line:match("^%s*static%s+([%u%d_]+)%s*:%s*&?%[")
      if name then
        found[path] = found[path] or {}
        table.insert(found[path], name)
      end
    end
    file:close()
  end
  return found
end

-- rust_files(crate): the .rs files under crate/src, sorted.
function M.rust_files(crate)
  local pipe = assert(io.popen("cd '" .. crate .. "' && find src -name '*.rs' -type f | LC_ALL=C sort"))
  local files = {}
  for line in pipe:lines() do files[#files + 1] = line end
  pipe:close()
  return files
end

return M
