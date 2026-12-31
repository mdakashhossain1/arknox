import { useNavigate, useParams } from 'react-router'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@/components/ui/tabs'
import { PageHeader } from '../../components/PageHeader'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { usePageTitle } from '../../usePageTitle'
import { useTabInView } from '../../useTabInView'
import { NotFound } from '../NotFound'
import { AiConnection } from './AiConnection'
import { Banners } from './Banners'
import { Categories } from './Categories'
import { Faq } from './Faq'
import { Portfolio } from './Portfolio'
import { Posts } from './Posts'
import { Testimonials } from './Testimonials'

const sections = [
  { id: 'posts', label: m.content_posts, Panel: Posts },
  { id: 'categories', label: m.content_categories, Panel: Categories },
  { id: 'faq', label: m.content_faq, Panel: Faq },
  { id: 'testimonials', label: m.content_testimonials, Panel: Testimonials },
  { id: 'portfolio', label: m.content_portfolio, Panel: Portfolio },
  { id: 'banners', label: m.content_banners, Panel: Banners },
  { id: 'ai', label: m.content_ai, Panel: AiConnection },
]

/** Content: what the public website shows. Staff with manage_content only. */
export function Content() {
  const { section = 'posts' } = useParams()
  const staff = useStaff()
  if (!can(staff.role, 'manage_content') || !sections.some(({ id }) => id === section)) return <NotFound />
  return <Sections section={section} />
}

function Sections({ section }: { section: string }) {
  const navigate = useNavigate()
  usePageTitle(m.content_title())
  const tabBar = useTabInView(section)
  return (
    <div className="flex w-full flex-col gap-6">
      <PageHeader title={m.content_title()} description={m.content_description()} />
      <Tabs value={section} onValueChange={(next) => void navigate(next === 'posts' ? '/content' : `/content/${next}`)}>
        <div ref={tabBar} className="overflow-x-auto overflow-y-hidden border-b">
          <TabsList variant="underline">
            {sections.map(({ id, label }) => (
              <TabsTab key={id} value={id}>
                {label()}
              </TabsTab>
            ))}
          </TabsList>
        </div>
        {sections.map(({ id, Panel }) => (
          <TabsPanel key={id} value={id} className="flex flex-col gap-6 pt-4">
            {id === section && <Panel />}
          </TabsPanel>
        ))}
      </Tabs>
    </div>
  )
}
