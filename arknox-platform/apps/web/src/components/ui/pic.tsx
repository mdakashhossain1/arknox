import type { PhotoData } from "@/data/photos";

interface PicProps {
  photo: PhotoData;
  alt: string;
  sizes?: string;
  priority?: boolean;
  className?: string;
}

const Pic = ({ photo, alt, sizes = "100vw", priority = false, className }: PicProps) => (
  <picture>
    <source type="image/avif" srcSet={photo.avif} sizes={sizes} />
    <img
      src={photo.src}
      srcSet={photo.webp}
      sizes={sizes}
      width={photo.width}
      height={photo.height}
      alt={alt}
      loading={priority ? "eager" : "lazy"}
      fetchPriority={priority ? "high" : "auto"}
      decoding="async"
      className={className}
    />
  </picture>
);

export { Pic };
