#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <linux/fsverity.h>
#include <linux/memfd.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <unistd.h>

static void report(const char *op, long n) {
    int e=n<0?errno:0;
    printf("%s ret=%ld errno=%d %s\n",op,n,e,e?strerror(e):"ok");
}
static int measure(int fd, const char* name) {
    struct { struct fsverity_digest d; unsigned char bytes[64]; } result;
    memset(&result,0,sizeof(result));
    result.d.digest_size=64;
    int n=ioctl(fd,FS_IOC_MEASURE_VERITY,&result);
    report(name,n);
    if(n==0){printf("verity_measure algorithm=%u size=%u digest=",result.d.digest_algorithm,result.d.digest_size);
        for(unsigned i=0;i<result.d.digest_size&&i<sizeof(result.bytes);i++){printf("%02x",result.bytes[i]);}puts("");}
    return n;
}
int main(int argc,char **argv){
    if(argc!=2){fprintf(stderr,"need new disposable directory argument\n");return 2;}
    char path[4096],old[4096];
    int np=snprintf(path,sizeof(path),"%s/invented.bin",argv[1]), no=snprintf(old,sizeof(old),"%s/renamed.bin",argv[1]);
    if(np<0 || no<0 || (size_t)np>=sizeof(path) || (size_t)no>=sizeof(old))return 2;
    int fd=open(path,O_WRONLY|O_CREAT|O_EXCL|O_CLOEXEC,0600);
    if(fd<0){perror("create only");return 3;}
    unsigned char b[8192];for(size_t i=0;i<sizeof(b);i++)b[i]=(unsigned char)((i*17+31)%251);
    if(write(fd,b,sizeof(b))!=sizeof(b)||fsync(fd)||close(fd)){perror("write invented");return 3;}
    fd=open(path,O_RDONLY|O_CLOEXEC|O_NOFOLLOW);
    if(fd<0)return 3;
    measure(fd,"fsverity_measure_before");
    struct fsverity_enable_arg req={.version=1,.hash_algorithm=FS_VERITY_HASH_ALG_SHA256,.block_size=4096};
    int enabled=ioctl(fd,FS_IOC_ENABLE_VERITY,&req);report("fsverity_enable_sha256",enabled);
    if(enabled==0) {
        measure(fd,"fsverity_measure_after");
        int w=open(path,O_WRONLY|O_CLOEXEC|O_NOFOLLOW);report("verity_open_write",w);
        if(w>=0){report("verity_pwrite",pwrite(w,"x",1,0));close(w);}
        report("verity_truncate",truncate(path,1));
        unsigned char r[8192];ssize_t n=pread(fd,r,sizeof(r),0);report("verity_read",n);
        printf("verity_read_original=%d\n",n==sizeof(r)&&memcmp(b,r,sizeof(r))==0);
        // No unlink of non-probe state. Rename then create another invented
        // inode to show the measured digest does not pin the pathname.
        report("verity_rename",rename(path,old));measure(fd,"verity_measure_original_descriptor_after_rename");
        int replacement=open(path,O_WRONLY|O_CREAT|O_EXCL|O_CLOEXEC,0600);report("replacement_create",replacement);
        if(replacement>=0){write(replacement,b,sizeof(b));close(replacement);replacement=open(path,O_RDONLY|O_CLOEXEC|O_NOFOLLOW);if(replacement>=0){measure(replacement,"replacement_measure_not_verity");close(replacement);}}
    }
    close(fd);
    int m=memfd_create("idea-invented-sealed-probe",MFD_CLOEXEC|MFD_ALLOW_SEALING);
    report("memfd_create",m);
    if(m<0)return 0;
    report("memfd_write",write(m,b,sizeof(b)));
    int want=F_SEAL_WRITE|F_SEAL_GROW|F_SEAL_SHRINK|F_SEAL_SEAL;
    report("memfd_add_seals",fcntl(m,F_ADD_SEALS,want));
    int actual=fcntl(m,F_GET_SEALS);report("memfd_get_seals",actual);
    printf("memfd_all_required_seals=%d\n",(actual&want)==want);
    report("memfd_pwrite",pwrite(m,"x",1,0));
    report("memfd_shrink",ftruncate(m,1));
    report("memfd_grow",ftruncate(m,16384));
    void *wmap=mmap(NULL,sizeof(b),PROT_READ|PROT_WRITE,MAP_SHARED,m,0);
    report("memfd_writable_shared_map",wmap==MAP_FAILED?-1:0);
    if(wmap!=MAP_FAILED)munmap(wmap,sizeof(b));
    unsigned char r[8192];ssize_t n=pread(m,r,sizeof(r),0);report("memfd_read",n);
    printf("memfd_read_original=%d\n",n==sizeof(r)&&memcmp(b,r,sizeof(r))==0);
    // Distinguish a sealed historical snapshot from original path bytes:
    // on this invented mutable path, a successful same-size write leaves
    // the sealed memory unchanged, and therefore is not current-source proof.
    int mutable=open(path,O_RDWR|O_CLOEXEC|O_NOFOLLOW);
    report("mutable_original_open",mutable);
    if(mutable>=0){
        report("mutable_original_pwrite",pwrite(mutable,"x",1,0));
        unsigned char file_byte=0,mem_byte=0;
        ssize_t a=pread(mutable,&file_byte,1,0),z=pread(m,&mem_byte,1,0);
        printf("sealed_snapshot_diverges_from_current_path=%d\n",a==1&&z==1&&file_byte!=mem_byte&&mem_byte==b[0]);close(mutable);
    }
    close(m);return 0;
}
