import { describe, expect, it } from 'vitest';
import { duration, stopwatch } from './format';
describe('display formatting', () => {
 it('aggregates before flooring to whole minutes', () => expect(duration(119999)).toBe('0:01'));
 it('renders running stopwatch seconds', () => expect(stopwatch(3661000)).toBe('01:01:01'));
 it('handles invalid and negative input', () => expect(duration(-1)).toBe('0:00'));
});
