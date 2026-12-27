p = r'C:\\Users\\siddh\\Downloads\\ABC\\Omni\\src\\interpret.py' 
s = open(p).read() 
old = '    def interpret_program(self, program: Program) -        \\\\" \\\\Interpret a full program: evaluate items in "order.\\\\\\\\n        last: Value = NilValue()' 
new = '    def interpret_program(self, program: Program) -        \\\\" \\\\Interpret a full program: evaluate items in "order.\\\\\\\\n        enforce_resource_limits()\\n        check_memory_budget()\\n        last: Value = NilValue()' 
if old in s: 
    s = s.replace(old, new, 1) 
    open(p, 'w').write(s) 
    print('Patched interpret_program') 
else: 
    print('Pattern not found') 
