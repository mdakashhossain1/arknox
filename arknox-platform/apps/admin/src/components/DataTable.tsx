import { ArrowDown01Icon, ArrowUp01Icon, ArrowUpDownIcon } from '@hugeicons/core-free-icons'
import {
  flexRender,
  getCoreRowModel,
  getSortedRowModel,
  useReactTable,
  type ColumnDef,
  type RowData,
  type SortingState,
  type Updater,
} from '@tanstack/react-table'
import { useState, type MouseEvent, type ReactNode } from 'react'
import { CardFrame, CardFrameFooter } from '@/components/ui/card'
import { Pagination, PaginationContent, PaginationItem, PaginationNext, PaginationPrevious } from '@/components/ui/pagination'
import { Skeleton } from '@/components/ui/skeleton'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table'
import { Button } from '@/components/ui/button'
import { cn } from '@/lib/utils'
import { formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { Icon } from './Icon'

declare module '@tanstack/react-table' {
  interface ColumnMeta<TData extends RowData, TValue> {
    className?: string
  }
}

type Paging = { page: number; pageSize: number; total: number; onPageChange: (page: number) => void }

type Props<T> = {
  columns: ColumnDef<T>[]
  rows?: T[]
  rowId: (row: T) => string
  renderCard: (row: T) => ReactNode
  onOpen?: (row: T) => void
  sorting?: SortingState
  onSortingChange?: (sorting: SortingState) => void
  paging?: Paging
  empty: ReactNode
  failure?: ReactNode
  label: string
}

const ignoreRowClick = (event: MouseEvent) => !!(event.target as HTMLElement).closest('a,button,[role=menuitem]')

export function DataTable<T>({ columns, rows, rowId, renderCard, onOpen, sorting, onSortingChange, paging, empty, failure, label }: Props<T>) {
  const [localSorting, setLocalSorting] = useState<SortingState>([])
  const manual = !!onSortingChange
  const currentSorting = sorting ?? localSorting
  const table = useReactTable({
    columns,
    data: rows ?? [],
    getRowId: rowId,
    state: { sorting: currentSorting },
    onSortingChange: (updater: Updater<SortingState>) => {
      const next = typeof updater === 'function' ? updater(currentSorting) : updater
      if (onSortingChange) onSortingChange(next)
      else setLocalSorting(next)
    },
    manualSorting: manual,
    enableSortingRemoval: false,
    getCoreRowModel: getCoreRowModel(),
    getSortedRowModel: getSortedRowModel(),
  })

  const loading = !rows && !failure
  const nothing = !failure && rows?.length === 0
  const pages = paging ? Math.max(1, Math.ceil(paging.total / paging.pageSize)) : 1

  return (
    <CardFrame className="w-full" aria-busy={loading}>
      {failure || nothing ? (
        <div className="rounded-[inherit] bg-card">{failure ?? empty}</div>
      ) : (
        <>
          <div className="max-lg:hidden">
            <Table variant="card" aria-label={label}>
              <TableHeader>
                {table.getHeaderGroups().map((group) => (
                  <TableRow key={group.id} className="hover:bg-transparent">
                    {group.headers.map((header) => {
                      const sorted = header.column.getIsSorted()
                      return (
                        <TableHead
                          key={header.id}
                          className={header.column.columnDef.meta?.className}
                          aria-sort={sorted ? (sorted === 'asc' ? 'ascending' : 'descending') : undefined}
                        >
                          {header.column.getCanSort() ? (
                            <Button
                              variant="ghost"
                              size="sm"
                              className="-ms-2.5 font-medium text-muted-foreground"
                              onClick={header.column.getToggleSortingHandler()}
                            >
                              {flexRender(header.column.columnDef.header, header.getContext())}
                              <Icon icon={sorted === 'asc' ? ArrowUp01Icon : sorted === 'desc' ? ArrowDown01Icon : ArrowUpDownIcon} />
                            </Button>
                          ) : (
                            flexRender(header.column.columnDef.header, header.getContext())
                          )}
                        </TableHead>
                      )
                    })}
                  </TableRow>
                ))}
              </TableHeader>
              <TableBody>
                {loading
                  ? Array.from({ length: 8 }, (_, row) => (
                      <TableRow key={row}>
                        {columns.map((column, cell) => (
                          <TableCell key={cell} className={column.meta?.className}>
                            <Skeleton className={cn('h-4', cell === 0 ? 'my-2 w-40' : 'w-16')} />
                          </TableCell>
                        ))}
                      </TableRow>
                    ))
                  : table.getRowModel().rows.map((row) => (
                      <TableRow
                        key={row.id}
                        className={cn(onOpen && 'cursor-pointer')}
                        onClick={onOpen ? (event) => ignoreRowClick(event) || onOpen(row.original) : undefined}
                      >
                        {row.getVisibleCells().map((cell) => (
                          <TableCell key={cell.id} className={cn('py-2.5', cell.column.columnDef.meta?.className)}>
                            {typeof cell.column.columnDef.cell === 'function' ? cell.column.columnDef.cell(cell.getContext()) : cell.column.columnDef.cell}
                          </TableCell>
                        ))}
                      </TableRow>
                    ))}
              </TableBody>
            </Table>
          </div>
          <ul className="divide-y rounded-[inherit] bg-card lg:hidden" aria-label={label}>
            {loading
              ? Array.from({ length: 5 }, (_, row) => (
                  <li key={row} className="flex flex-col gap-2 p-4">
                    <Skeleton className="h-4 w-40" />
                    <Skeleton className="h-4 w-56" />
                  </li>
                ))
              : table.getRowModel().rows.map((row) => (
                  <li
                    key={row.id}
                    className={cn('p-4', onOpen && 'cursor-pointer')}
                    onClick={onOpen ? (event) => ignoreRowClick(event) || onOpen(row.original) : undefined}
                  >
                    {renderCard(row.original)}
                  </li>
                ))}
          </ul>
        </>
      )}
      {paging && !failure && !!paging.total && (
        <CardFrameFooter className="flex flex-wrap items-center justify-between gap-2 px-4 py-2">
          <p className="text-muted-foreground text-sm tabular-nums" aria-live="polite">
            {m.showing_range({
              from: formatNumber((paging.page - 1) * paging.pageSize + 1),
              to: formatNumber(Math.min(paging.page * paging.pageSize, paging.total)),
              total: formatNumber(paging.total),
            })}
          </p>
          <Pagination className="mx-0 w-auto">
            <PaginationContent>
              <PaginationItem>
                <PaginationPrevious
                  render={<Button variant="outline" size="sm" disabled={paging.page <= 1} onClick={() => paging.onPageChange(paging.page - 1)} />}
                />
              </PaginationItem>
              <PaginationItem>
                <PaginationNext
                  render={<Button variant="outline" size="sm" disabled={paging.page >= pages} onClick={() => paging.onPageChange(paging.page + 1)} />}
                />
              </PaginationItem>
            </PaginationContent>
          </Pagination>
        </CardFrameFooter>
      )}
    </CardFrame>
  )
}
