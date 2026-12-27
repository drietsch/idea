"""Private temporary single-job worker. Exact old oracle, no external ACK."""
import sys,resource,json
from pathlib import Path
sys.path.insert(0,str(Path(__file__).parent/'gate-r2'))
import resume_scalable as r
from ci_constants import CONTRACT,INDEPENDENT_MEMORY
def main():
    directory=Path(sys.argv[1]);scope_sha=sys.argv[2]
    resource.setrlimit(resource.RLIMIT_AS,(INDEPENDENT_MEMORY,INDEPENDENT_MEMORY))
    local={**CONTRACT,'approved_ci_scope_sha256':scope_sha}
    asset=directory/'wikidata-20261223-lexemes.json.bz2'
    result=r.run(asset,directory/'census.bin',directory/'receipts.ndjson',directory/'ledger',CONTRACT['source_sha256'],CONTRACT['census_sha256'],CONTRACT['receipt_sha256'],50000,actual_contract=local)
    # Complete local sealed ranges; no durable head/recovery claim, no archive.
    seals=sorted((directory/'ledger').glob('seal-*'))
    r.req(len(seals)==74 and r.readj(seals[-1]/'seal.json')['descriptor']['phase']=='complete','complete_74_seals_required')
    r.write_new(directory/'private-final-result.json',r.canon(result))
if __name__=='__main__':main()
