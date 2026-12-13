use std::time::Duration;

use criterion::measurement::{Measurement, ValueFormatter, WallTime};

pub struct CpuTime;

impl Measurement for CpuTime {
    type Intermediate = Duration;
    type Value = Duration;

    fn start(&self) -> Duration {
        now()
    }

    fn end(&self, start: Duration) -> Duration {
        now() - start
    }

    fn add(&self, a: &Duration, b: &Duration) -> Duration {
        *a + *b
    }

    fn zero(&self) -> Duration {
        Duration::ZERO
    }

    fn to_f64(&self, value: &Duration) -> f64 {
        value.as_nanos() as f64
    }

    fn formatter(&self) -> &dyn ValueFormatter {
        const WALL_TIME: &WallTime = &WallTime;
        WALL_TIME.formatter()
    }
}

#[cfg(unix)]
fn now() -> Duration {
    thread_time() + children_time()
}

#[cfg(unix)]
fn thread_time() -> Duration {
    let mut time: libc::timespec = unsafe { std::mem::zeroed() };
    let result =
        unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, std::ptr::addr_of_mut!(time)) };
    assert_eq!(result, 0, "failed to get the thread CPU time");
    Duration::new(time.tv_sec as u64, time.tv_nsec as u32)
}

#[cfg(unix)]
fn children_time() -> Duration {
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    let result = unsafe { libc::getrusage(libc::RUSAGE_CHILDREN, std::ptr::addr_of_mut!(usage)) };
    assert_eq!(result, 0, "failed to get the CPU time of child processes");
    let duration =
        |time: libc::timeval| Duration::new(time.tv_sec as u64, time.tv_usec as u32 * 1000);
    duration(usage.ru_utime) + duration(usage.ru_stime)
}

#[cfg(windows)]
fn now() -> Duration {
    use std::ptr;
    use std::sync::OnceLock;

    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectBasicAccountingInformation,
        QueryInformationJobObject, JOBOBJECT_BASIC_ACCOUNTING_INFORMATION,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    static JOB: OnceLock<usize> = OnceLock::new();
    let job = *JOB.get_or_init(|| {
        let job = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
        assert!(!job.is_null(), "failed to create a job object");
        let result = unsafe { AssignProcessToJobObject(job, GetCurrentProcess()) };
        assert_ne!(result, 0, "failed to assign the process to the job object");
        job as usize
    });

    let mut info: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = unsafe { std::mem::zeroed() };
    let result = unsafe {
        QueryInformationJobObject(
            job as _,
            JobObjectBasicAccountingInformation,
            ptr::addr_of_mut!(info).cast(),
            std::mem::size_of_val(&info) as u32,
            ptr::null_mut(),
        )
    };
    assert_ne!(result, 0, "failed to query the job object");
    Duration::from_nanos((info.TotalUserTime + info.TotalKernelTime) as u64 * 100)
}

#[cfg(not(any(unix, windows)))]
fn now() -> Duration {
    use std::sync::OnceLock;
    use std::time::Instant;

    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed()
}
