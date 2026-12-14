/* Apply resource limits, then replace this process with the command.

   Bubblewrap creates a fresh pid namespace. The limits have to be set
   inside that namespace. Setting them on the host counts every process
   you already have open, and the jail can fail to start.
*/
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/resource.h>
#include <unistd.h>

static unsigned long long parse_number(const char *text) {
    char *end = NULL;
    errno = 0;
    unsigned long long value = strtoull(text, &end, 10);
    if (errno != 0 || end == text || *end != '\0') {
        fprintf(stderr, "limit-exec: bad number %s\n", text);
        exit(127);
    }
    return value;
}

static int set_limit(int resource, unsigned long long value) {
    struct rlimit limit;
    limit.rlim_cur = (rlim_t)value;
    limit.rlim_max = (rlim_t)value;
    if (setrlimit(resource, &limit) != 0) {
        perror("setrlimit");
        return -1;
    }
    return 0;
}

int main(int argc, char **argv) {
    if (argc < 8) {
        fprintf(stderr, "usage: limit-exec AS NPROC CPU NOFILE FSIZE -- cmd...\n");
        return 127;
    }

    unsigned long long address_space = parse_number(argv[1]);
    unsigned long long processes = parse_number(argv[2]);
    unsigned long long cpu_seconds = parse_number(argv[3]);
    unsigned long long open_files = parse_number(argv[4]);
    unsigned long long file_size = parse_number(argv[5]);
    if (argv[6][0] != '-' || argv[6][1] != '-' || argv[6][2] != '\0') {
        fprintf(stderr, "limit-exec: missing --\n");
        return 127;
    }

    if (set_limit(RLIMIT_AS, address_space) || set_limit(RLIMIT_NPROC, processes) ||
        set_limit(RLIMIT_CPU, cpu_seconds) || set_limit(RLIMIT_NOFILE, open_files) ||
        set_limit(RLIMIT_FSIZE, file_size) || set_limit(RLIMIT_CORE, 0)) {
        return 127;
    }

    execvp(argv[7], &argv[7]);
    perror("execvp");
    return 127;
}
