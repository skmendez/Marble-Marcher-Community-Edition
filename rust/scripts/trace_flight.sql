-- Run locally on an Android system trace of one Chrome tab. Report the
-- busiest ChromeChildSurface, excluding ambiguous display tokens. A frame's
-- app end includes posting the buffer and the render fence. The rest of
-- its time through SurfaceFlinger includes composition and display.
CREATE PERFETTO TABLE flight_origin AS
SELECT coalesce(min(ts),trace_start()) AS start_ns
FROM clock_snapshot WHERE clock_name='REALTIME';

CREATE PERFETTO TABLE flight_frames AS
WITH app AS (
  SELECT upid,layer_name,ts,ts+dur AS ready,display_frame_token AS token,jank_type
  FROM actual_frame_timeline_slice
  WHERE layer_name GLOB '*ChromeChildSurface*' AND dur>=0 AND display_frame_token>0
), tab AS (
  SELECT upid,layer_name FROM app
  GROUP BY upid,layer_name ORDER BY count(*) DESC LIMIT 1
), display AS (
  SELECT display_frame_token AS token,max(ts+dur) AS shown
  FROM actual_frame_timeline_slice
  WHERE upid IN (SELECT upid FROM process WHERE name GLOB '*/surfaceflinger')
    AND layer_name IS NULL AND dur>=0
  GROUP BY display_frame_token HAVING count(*)=1
)
SELECT (shown-start_ns)/1e9 AS seconds,
       (shown-lag(shown) OVER (ORDER BY shown))/1e6 AS gap_ms,
       (shown-ts)/1e6 AS total_ms, (shown-ready)/1e6 AS after_ready_ms,
       jank_type GLOB '*Buffer Stuffing*' AS buffered
FROM app JOIN tab USING (upid,layer_name) JOIN display USING (token)
CROSS JOIN flight_origin
GROUP BY token HAVING count(*)=1;

-- Frequency is a device-wide clock. Weight by elapsed time at each
-- setting. Leave unobserved values blank even when a frame is available.
CREATE PERFETTO TABLE flight_clock AS
SELECT (ts-start_ns)/1e9 AS begin_s,
       (lead(ts,1,trace_end()) OVER (ORDER BY ts)-start_ns)/1e9 AS end_s,
       value/1000 AS mhz
FROM counter CROSS JOIN flight_origin
WHERE track_id=(SELECT id FROM track WHERE type='gpu_frequency' AND name='gpufreq'
                ORDER BY id LIMIT 1);

-- Samsung frequency requests are events. Report only the last new
-- request in each second, without assuming when it expired or that
-- the driver applied it. Many devices expose no such events.
CREATE PERFETTO TABLE flight_limits AS
SELECT (ts-start_ns)/1000000000 AS s, ts,
       cast(substr(name,instr(name,'[GPUMaxFreq / ')+length('[GPUMaxFreq / ')) AS int) AS mhz
FROM slice CROSS JOIN flight_origin
WHERE name GLOB 'Acquired ID*' AND instr(name,'[GPUMaxFreq / ')>0;

-- First and last seconds may be partial. Gaps are attributed to the
-- second when the later frame appeared. 25 ms = 1.5 intervals at 60 Hz.
WITH bins AS (
  SELECT cast(seconds AS int) AS s,count(*) AS presented,
         round(percentile(gap_ms,50),2) AS median_gap_ms,
         round(max(gap_ms),2) AS longest_gap_ms,sum(gap_ms>25) AS over_25,
         round(percentile(total_ms,50),2) AS median_total_ms,
         round(percentile(after_ready_ms,50),2) AS median_after_ready_ms,
         sum(buffered) AS buffered_frames
  FROM flight_frames GROUP BY s
), weights AS (
  SELECT s,mhz,min(s+1,end_s)-max(s,begin_s) AS dt
  FROM bins JOIN flight_clock ON begin_s<s+1 AND end_s>s
)
SELECT bins.*,
       (SELECT round(sum(mhz*dt)/sum(dt)) FROM weights WHERE weights.s=bins.s) AS mean_mhz,
       (SELECT mhz FROM flight_limits WHERE flight_limits.s=bins.s AND mhz>0
        ORDER BY ts DESC LIMIT 1) AS requested_max_mhz
FROM bins ORDER BY s;
