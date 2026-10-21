import os
import sys

sz = os.path.getsize(sys.argv[1])
sector_sz = (sz + 511)//512
if sector_sz >= 128:
    print(f"WARNING!! Stage2 too large: ceil({sz}/512) = {sector_sz} >= 128", file=sys.stderr)
print(sector_sz+10)