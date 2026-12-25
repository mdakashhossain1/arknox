// The documents that back the claims on the website. Each is a redacted copy kept in
// public/assets/certificates (no address, phone, email or QR code); the originals are never
// published. Pages cite them by id, so a claim and its proof always match.
import { m } from '../paraglide/messages';

type Text = typeof m.certificate_iso;

export type DocumentId = 'trademark' | 'iso' | 'udyam' | 'gst';

export type SiteDocument = {
  id: DocumentId;
  title: Text;
  proves: Text;
  detail?: Text;
  issuer: Text;
  number: string;
  date: { label: Text; iso: string };
  validUntil?: string;
  file: string;
  verify: string;
  /** English names, for structured data and the files made for AI tools. */
  english: { title: string; issuer: string; category: string };
};

export const documents: Record<DocumentId, SiteDocument> = {
  trademark: {
    id: 'trademark',
    title: m.doc_trademark_title,
    proves: m.doc_trademark_text,
    issuer: m.doc_issuer_tm,
    number: '6590479',
    date: { label: m.doc_label_registered, iso: '2024-08-24' },
    file: '/assets/certificates/trademark_arknox_6590479.pdf',
    verify: 'https://tmrsearch.ipindia.gov.in/tmrpublicsearch/',
    english: { title: 'Registered trademark "Arknox", Class 42', issuer: 'Trade Marks Registry, Mumbai, Government of India', category: 'trademark registration' },
  },
  iso: {
    id: 'iso',
    title: m.certificate_iso,
    proves: m.certificate_iso_text,
    detail: m.doc_iso_detail,
    issuer: m.doc_issuer_iso,
    number: 'E20240913795',
    date: { label: m.doc_label_issued, iso: '2024-09-26' },
    validUntil: '2027-09-25',
    file: '/assets/certificates/ARKNOX_QMS_iso.pdf',
    verify: 'https://www.iafcertsearch.org/search/certifications',
    english: { title: 'ISO 9001:2015 quality management system certificate', issuer: 'Royal Assessments Pvt. Ltd. (accredited by EGAC)', category: 'certification' },
  },
  udyam: {
    id: 'udyam',
    title: m.certificate_msme,
    proves: m.certificate_msme_text,
    detail: m.doc_udyam_detail,
    issuer: m.doc_issuer_udyam,
    number: 'UDYAM-TR-02-0007126',
    date: { label: m.doc_label_registered, iso: '2024-08-12' },
    file: '/assets/certificates/Print_Udyam_Registration_Certificate.pdf',
    verify: 'https://udyamregistration.gov.in/',
    english: { title: 'Udyam registration (MSME)', issuer: 'Ministry of MSME, Government of India', category: 'registration' },
  },
  gst: {
    id: 'gst',
    title: m.certificate_gst,
    proves: m.certificate_gst_text,
    issuer: m.doc_issuer_gst,
    number: '16BIHPH4252H1ZE',
    date: { label: m.doc_label_valid_from, iso: '2024-08-05' },
    file: '/assets/certificates/rc_gst.pdf',
    verify: 'https://services.gst.gov.in/services/searchtp',
    english: { title: 'GST registration', issuer: 'Goods and Services Tax, Government of India', category: 'registration' },
  },
};

export const documentList = Object.values(documents);

export const documentDate = (iso: string, locale: string) => new Intl.DateTimeFormat(locale, { dateStyle: 'long', timeZone: 'UTC' }).format(new Date(iso));
