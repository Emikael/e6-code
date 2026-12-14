/* ENG-456 experiment E13: write this program's fd 3, arguments and environment to a log file of its own, then run
 * the real program with the same arguments and environment. LOGBASE and REAL are set when it is compiled; REAL "-"
 * logs and exits 0. The run's name, a folder under LOGBASE, is read from LOGBASE/current. */
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/time.h>
#include <unistd.h>

extern char **environ;

int main(int argc, char **argv) {
  struct stat st;
  /* before any file is opened here, so that a free fd 3 is not taken by one of ours */
  const char *fd3 = fstat(3, &st) != 0 ? "absent" : S_ISFIFO(st.st_mode) ? "a pipe" : "open, not a pipe";
  char run[256] = "", path[1024];
  FILE *c = fopen(LOGBASE "/current", "r");
  if (c) {
    if (fgets(run, sizeof run, c)) run[strcspn(run, "\n")] = 0;
    fclose(c);
  }
  struct timeval tv;
  gettimeofday(&tv, 0);
  snprintf(path, sizeof path, LOGBASE "/%s/%ld%06d.%d", run, (long)tv.tv_sec, (int)tv.tv_usec, (int)getpid());
  int fd = open(path, O_WRONLY | O_CREAT | O_EXCL, 0600);
  FILE *f = fd < 0 ? 0 : fdopen(fd, "w");
  if (!f) {
    fprintf(stderr, "e13 logger: cannot write %s: %s\n", path, strerror(errno));
    return 127;
  }
  fprintf(f, "exe %s\nparent %d\nfd3 %s\n", REAL, (int)getppid(), fd3);
  for (int i = 0; i < argc; i++) fprintf(f, "argv[%d] %s\n", i, argv[i]);
  for (char **e = environ; *e; e++) fprintf(f, "env %s\n", *e);
  fclose(f);
  if (strcmp(REAL, "-") == 0) return 0;
  execv(REAL, argv);
  fprintf(stderr, "e13 logger: exec %s: %s\n", REAL, strerror(errno));
  return 127;
}
