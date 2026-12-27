p = r'C:\\Users\\siddh\\Downloads\\ABC\\Omni\\src\\interpret.py' 
s = open(p).read() 
s = s.replace('def main():', 'def main():\\n    enforce_resource_limits()\\n    check_memory_budget()') 
s = s.replace('        last: Value = NilValue()\\n        for item in program.items:', '        enforce_resource_limits()\\n        check_memory_budget()\\n        last: Value = NilValue()\\n        for item in program.items:') 
open(p, 'w').write(s) 
print('Patched') 
