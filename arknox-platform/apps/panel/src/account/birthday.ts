/** Days in a month; February counts 29 so a leap-day birthday can be given without a year. */
export const daysIn = (month: number, year?: number) =>
  month === 2 ? (year === undefined || new Date(Date.UTC(year, 1, 29)).getUTCMonth() === 1 ? 29 : 28) : [4, 6, 9, 11].includes(month) ? 30 : 31
