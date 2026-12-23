import { useState } from 'react'
import { useNavigate } from 'react-router'
import { CurrencyField } from '../../components/CurrencyField'
import { FormDialog } from '../../components/FormDialog'
import { MoneyField } from '../../components/MoneyField'
import { TextField } from '../../components/TextField'
import { slugOf, storeApi, type Category, type Localized } from '../../data/store'
import { m } from '../../paraglide/messages'
import { LanguageTabs } from '../content/shared'

const slugPattern = '[a-z0-9]+(-[a-z0-9]+)*'

/** A new product starts off sale with its English title and price; the rest is added on its page. */
export function NewProductDialog({ onClose }: { onClose: () => void }) {
  const navigate = useNavigate()
  const [title, setTitle] = useState('')
  const [slug, setSlug] = useState('')
  const [touched, setTouched] = useState(false)
  const [currency, setCurrency] = useState('INR')
  const [price, setPrice] = useState<number | null>(null)
  return (
    <FormDialog
      title={m.store_new_product()}
      description={m.store_new_product_hint()}
      submitLabel={m.store_create()}
      done={m.store_product_created()}
      blocked={!price || !slug}
      onClose={onClose}
      onSubmit={async () => {
        const pid = await storeApi.createProduct({
          slug,
          title: { en: title.trim() },
          summary: { en: '' },
          description: { en: '' },
          currency,
          price: price!,
          downloadLimit: 5,
          downloadDays: 30,
        })
        void navigate(`/store/products/${pid}`)
      }}
    >
      <TextField
        name="title"
        label={m.store_title_en()}
        required
        minLength={2}
        maxLength={150}
        autoComplete="off"
        value={title}
        onValueChange={(value) => {
          setTitle(value)
          if (!touched) setSlug(slugOf(value))
        }}
      />
      <TextField
        name="slug"
        label={m.store_slug()}
        hint={m.store_slug_hint()}
        required
        dir="ltr"
        pattern={slugPattern}
        autoComplete="off"
        value={slug}
        onValueChange={(value) => {
          setTouched(true)
          setSlug(value)
        }}
      />
      <div className="grid gap-4 sm:grid-cols-2">
        <MoneyField name="price" label={m.store_price_before_tax()} currency={currency} value={price} onValueChange={setPrice} />
        <CurrencyField name="currency" label={m.currency()} value={currency} onValueChange={setCurrency} />
      </div>
    </FormDialog>
  )
}

export function CategoryDialog({ category, onClose, onSaved }: { category?: Category; onClose: () => void; onSaved: () => void }) {
  const [name, setName] = useState<Localized>(category?.name ?? { en: '' })
  const [slug, setSlug] = useState(category?.slug ?? '')
  const [touched, setTouched] = useState(!!category)
  return (
    <FormDialog
      title={category ? m.store_edit_category() : m.store_new_category()}
      submitLabel={m.save()}
      done={m.saved()}
      blocked={!slug}
      onClose={onClose}
      onSubmit={async () => {
        await storeApi.saveCategory({ slug, name: { en: name.en.trim(), hi: name.hi?.trim() || undefined, ar: name.ar?.trim() || undefined }, position: category?.position ?? 0 }, category?.pid)
        onSaved()
      }}
    >
      <LanguageTabs filled={(code) => !!name[code]?.trim()}>
        {(code) => (
          <TextField
            name={`name_${code}`}
            label={m.store_category_name()}
            lang={code}
            dir="auto"
            required={code === 'en'}
            minLength={code === 'en' ? 2 : undefined}
            maxLength={80}
            autoComplete="off"
            value={name[code] ?? ''}
            onValueChange={(value) => {
              setName({ ...name, [code]: value })
              if (code === 'en' && !touched) setSlug(slugOf(value))
            }}
          />
        )}
      </LanguageTabs>
      <TextField
        name="slug"
        label={m.store_slug()}
        hint={m.store_slug_hint()}
        required
        dir="ltr"
        pattern={slugPattern}
        autoComplete="off"
        value={slug}
        onValueChange={(value) => {
          setTouched(true)
          setSlug(value)
        }}
      />
    </FormDialog>
  )
}
