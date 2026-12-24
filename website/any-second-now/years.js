// @ts-check
// The longest wait between two blocks of each finished year since 2009: seconds, and when it ended. From every block's own time (series/timestamp_monotonic/height).
// The running year isn't here: the page counts it itself. A finished one that's missing has no bar, and scripts/home.mjs says so.
// Left out: the five days before the first block after the very first, and August 15, 2010, where 411 minutes show only that hours of blocks were replaced.
/** @type {[seconds: number, at: string][]} */
export const YEARS = [[90532, "2009-05-23T14:43Z"], [12534, "2010-01-02T09:05Z"], [8690, "2011-11-30T01:16Z"], [6837, "2012-01-26T19:52Z"], [7706, "2013-11-17T23:36Z"], [7223, "2014-05-19T21:08Z"], [6524, "2015-01-12T21:12Z"], [6482, "2016-08-15T22:02Z"], [5954, "2017-02-06T21:10Z"], [5928, "2018-12-18T08:06Z"], [7137, "2019-09-30T17:07Z"], [6790, "2020-03-15T08:39Z"], [8354, "2021-07-01T12:46Z"], [6902, "2022-10-25T15:33Z"], [6109, "2023-12-02T14:44Z"], [7303, "2024-01-07T07:53Z"], [7204, "2025-11-04T03:48Z"]];
