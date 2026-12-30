/**
 * The hours of every day in which the office may use the whole 5-hour limit, whatever stops are set. `from`
 * and `to` are times such as `09:00`, and may go over midnight.
 */
export interface FullHoursChoice {
  enabled: boolean;
  from: string;
  to: string;
}
