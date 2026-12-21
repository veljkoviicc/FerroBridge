// mtbench.cs - multithreaded integer work benchmark for native vs SDE/NUMA affinity comparison.
// Build: csc.exe /optimize+ /platform:x64 /out:mtbench.exe mtbench.cs
using System;
using System.Diagnostics;
using System.Threading;

class MTBench {
    static long iters;
    static int threads;
    static long[] results;

    static void Worker(int id) {
        ulong x = (ulong)(0x9E3779B97F4A7C15UL + (ulong)id * 0x100000001B3UL);
        long n = iters;
        ulong sum = 0;
        // fixed amount of scalar integer work per thread
        for (long i = 0; i < n; i++) {
            x ^= x << 13; x ^= x >> 7; x ^= x << 17;
            sum += x;
        }
        results[id] = unchecked((long)(sum ^ (ulong)n));
    }

    static int Main(string[] args) {
        threads = args.Length > 0 ? int.Parse(args[0]) : 1;
        iters = args.Length > 1 ? long.Parse(args[1]) : 20000000L;
        long mask = args.Length > 2 ? unchecked((long)Convert.ToUInt64(args[2], 16)) : 0L;
        if (mask != 0) {
            try { Process.GetCurrentProcess().ProcessorAffinity = new IntPtr(mask); }
            catch (Exception e) { Console.Error.WriteLine("affinity failed: " + e.Message); return 3; }
        }
        results = new long[threads];
        var start = new ManualResetEventSlim(false);
        var ths = new Thread[threads];
        for (int i = 0; i < threads; i++) {
            int id = i;
            ths[i] = new Thread(() => { start.Wait(); Worker(id); });
            ths[i].IsBackground = true;
            ths[i].Priority = ThreadPriority.Highest;
            ths[i].Start();
        }
        Thread.Sleep(150); // let threads spin up and block on the event
        var sw = Stopwatch.StartNew();
        start.Set();
        foreach (var t in ths) t.Join();
        sw.Stop();
        double sec = sw.Elapsed.TotalSeconds;
        double totalOps = (double)iters * threads;
        Console.WriteLine(string.Format(System.Globalization.CultureInfo.InvariantCulture,
            "threads={0},iters={1},elapsed_ms={2:F1},total_ops={3:F0},ops_per_sec={4:F0},affinity=0x{5:X}",
            threads, iters, sw.Elapsed.TotalMilliseconds, totalOps, totalOps / sec, mask));
        return 0;
    }
}
