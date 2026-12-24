import type { Company, RegistrationInput, SalesApi, StoredFile, Uploading } from './sales'
import { ApiError, type BankTransfer } from './types'

type Context = {
  reply: <T>(value: () => T, read?: boolean) => Promise<T>
  uuid: () => string
  scenario: () => string | null
  checkCode: (code: string) => void
  log: (target: string) => void
  bank: () => Promise<BankTransfer>
}

export async function upload(file: File, onProgress: Uploading, scenario: string | null): Promise<StoredFile> {
  for (const percent of [15, 45, 75, 100]) {
    await new Promise((resolve) => setTimeout(resolve, 120))
    onProgress(percent)
    if (scenario === 'upload' && percent >= 45) throw new ApiError('network')
  }
  return { name: file.name, size: file.size, url: URL.createObjectURL(file) }
}

const sampleFile = (name: string) => ({
  name,
  size: 184_320,
  url: URL.createObjectURL(new Blob(['Sample file'], { type: 'text/plain' })),
})

export function companyApi(context: Context) {
  const { reply, uuid, scenario } = context
  const registration = (name: string, number: string, show: boolean, rest: Partial<Company['registrations'][number]> = {}) => ({
    pid: uuid(),
    name,
    number,
    show,
    file: sampleFile('certificate.pdf'),
    ...rest,
  })
  const company: Omit<Company, 'bank'> = {
    details: {
      legalName: 'Sample Owner',
      tradeName: 'Sample Studio',
      businessType: 'proprietorship',
      website: 'https://studio.example',
      email: 'hello@studio.example',
      phone: '+91 90000 00000',
      address: 'Sample address line, replace before launch',
      city: 'Agartala',
      state: '16',
      postalCode: '799001',
      country: 'IN',
    },
    registrations: [
      registration('GST', '16AAAAA0000A1Z5', true, { from: '2024-04-01' }),
      registration('Udyam', 'UDYAM-TR-00-0000000', true),
      registration('ISO 9001:2015', 'ISO-0000001', true, { from: '2024-10-01', until: '2027-09-30' }),
      registration('Trade Mark', '0000001', false),
    ],
    signature: { name: 'Sample Owner', role: 'Proprietor', show: true },
    defaultTerms:
      '<p>Prices are valid until the date on this quotation.</p><ul><li>Work starts after the advance is received.</li><li>Changes to the scope are quoted separately.</li><li>Third-party charges, such as hosting and domains, are billed at cost unless listed above.</li></ul>',
  }
  let bankShown = true
  let bankForClients = false

  const read = async (): Promise<Company> => {
    const bank = await context.bank()
    return reply(
      () => ({
        ...company,
        registrations: scenario() === 'empty' ? [] : company.registrations,
        bank: {
          bankName: bank.bankName,
          accountEnding: bank.accountNumber.replace(/\s/g, '').slice(-4),
          code: bank.ifsc || bank.swift,
          show: bankShown,
          clients: bankForClients,
        },
      }),
      true,
    )
  }

  const api: Pick<
    SalesApi,
    | 'company'
    | 'saveCompanyDetails'
    | 'saveLogo'
    | 'saveRegistration'
    | 'removeRegistration'
    | 'saveSignature'
    | 'saveDefaultTerms'
    | 'saveBankOnDocuments'
    | 'saveBankForClients'
    | 'bankTransfer'
  > = {
    company: read,
    saveCompanyDetails: (details, code) =>
      reply(() => {
        context.checkCode(code)
        company.details = { ...details }
        context.log('company details')
      }),
    saveLogo: async (file, onProgress) => {
      const logo = await upload(file, onProgress, scenario())
      await reply(() => {
        company.logo = logo
        context.log('company logo')
      })
    },
    saveRegistration: async ({ pid, upload: chosen, ...input }: RegistrationInput, onProgress) => {
      const file = chosen && (await upload(chosen, onProgress, scenario()))
      await reply(() => {
        const current = company.registrations.find((item) => item.pid === pid)
        if (current) Object.assign(current, input, file && { file })
        else company.registrations.push({ ...input, pid: uuid(), file })
        context.log('registrations')
      })
    },
    removeRegistration: (pid) =>
      reply(() => {
        company.registrations = company.registrations.filter((item) => item.pid !== pid)
        context.log('registrations')
      }),
    saveSignature: async ({ upload: chosen, remove, ...input }, code) => {
      const image = chosen && (await upload(chosen, () => {}, scenario()))
      await reply(() => {
        context.checkCode(code)
        company.signature = { ...input, image: remove ? undefined : (image ?? company.signature.image) }
        context.log('signature')
      })
    },
    saveDefaultTerms: (terms) =>
      reply(() => {
        company.defaultTerms = terms
        context.log('default terms')
      }),
    saveBankOnDocuments: (show, code) =>
      reply(() => {
        context.checkCode(code)
        bankShown = show
        context.log('bank details on documents')
      }),
    saveBankForClients: (show, code) =>
      reply(() => {
        context.checkCode(code)
        bankForClients = show
        context.log('bank details for clients')
      }),
    bankTransfer: async () => {
      const bank = await context.bank()
      return reply(() => ({ ...bank }), true)
    },
  }

  return { api, current: () => company }
}
