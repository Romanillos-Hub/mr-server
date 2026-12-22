/** A video as the API answers it, for this feature's tests. */
export const VIDEO_ID = "vid_2HtQUwPKVvfDfZquL3oTVM";

export function videoDocument(attributes: Record<string, unknown> = {}) {
  return {
    data: {
      type: "videos",
      id: VIDEO_ID,
      attributes: {
        title: "Lavadero",
        description: "Donde se lavaba.",
        imageUrl: "https://ejemplo.org/lavadero.jpg",
        videoUrl: "https://ejemplo.org/lavadero.mp4",
        position: { latitude: 41.17, longitude: -2.55 },
        downloadUrl: "https://ejemplo.org/lavadero.zip",
        postUrl: "https://blog.romanillos.net/lavadero/",
        qrCode: "codigo-lavadero",
        videoLinks: [],
        createdAt: "2026-01-01T00:00:00Z",
        updatedAt: "2026-01-01T00:00:00Z",
        ...attributes,
      },
    },
  };
}
