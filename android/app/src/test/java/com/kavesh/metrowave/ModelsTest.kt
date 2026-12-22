package com.kavesh.metrowave

import com.kavesh.metrowave.bridge.NativeEngine
import com.kavesh.metrowave.model.HomePageData
import com.kavesh.metrowave.model.LikeResultDto
import com.kavesh.metrowave.model.LyricsPayloadDto
import com.kavesh.metrowave.model.MetroJson
import com.kavesh.metrowave.model.SettingsSnapshotDto
import com.kavesh.metrowave.model.YTItem
import com.kavesh.metrowave.ui.components.formatDurationMs
import com.kavesh.metrowave.ui.components.formatDurationSeconds
import com.kavesh.metrowave.ui.components.upgradeThumbnailUrl
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ModelsTest {
    @Test
    fun decodesPolymorphicHomePageEnvelopeCleanly() {
        val raw = """
            {
              "ok": true,
              "data": {
                "chips": [{"title":"Energize","params":"p1"}],
                "sections": [
                  {
                    "title": "Quick picks",
                    "items": [
                      {"kind":"song","id":"abc123","title":"Nightcall","artists":[{"name":"Kavinsky"}],"duration":258},
                      {"kind":"album","id":"alb1","title":"OutRun","artists":[{"name":"Kavinsky"}]}
                    ]
                  }
                ]
              }
            }
        """.trimIndent()
        val parsed = NativeEngine.unwrap<HomePageData>(raw).getOrThrow()
        assertEquals(1, parsed.chips.size)
        assertEquals("Energize", parsed.chips[0].title)
        assertEquals(2, parsed.sections[0].items.size)
        assertTrue(parsed.sections[0].items[0] is YTItem.Song)
        assertTrue(parsed.sections[0].items[1] is YTItem.Album)
    }

    @Test
    fun unwrapNullableHandlesMissingLyricsWithoutError() {
        val okEmpty = """{"ok":true}"""
        val lyr = NativeEngine.unwrapNullable<LyricsPayloadDto>(okEmpty).getOrThrow()
        assertNull(lyr)
    }

    @Test
    fun unwrapPropagatesRustErrorCleanly() {
        val errJson = """{"ok":false,"error":"HTTP 400"}"""
        val res = NativeEngine.unwrap<LikeResultDto>(errJson)
        assertTrue(res.isFailure)
        assertEquals("HTTP 400", res.exceptionOrNull()?.message)
    }

    @Test
    fun durationFormattingIsClean() {
        assertEquals("4:18", formatDurationSeconds(258))
        assertEquals("1:01:05", formatDurationMs(3665_000))
    }

    @Test
    fun upgradeThumbnailUrlRewritesLowResGoogleThumbnails() {
        val low = "https://lh3.googleusercontent.com/abc123=w120-h120-l90-rj"
        assertEquals(
            "https://lh3.googleusercontent.com/abc123=w1200-h1200-l90-rj",
            upgradeThumbnailUrl(low, 1200),
        )
        assertNull(upgradeThumbnailUrl(null, 544))
    }

    @Test
    fun decodesSettingsSnapshotV3Fields() {
        val raw = """
            {
              "ok": true,
              "data": {
                "themeMode": 1,
                "themePreset": "dark_slate",
                "materialYouEnabled": true,
                "onboardingCompleted": true,
                "preferredGenres": "Phonk,Bollywood",
                "contentCountry": "IN"
              }
            }
        """.trimIndent()
        val s = NativeEngine.unwrap<SettingsSnapshotDto>(raw).getOrThrow()
        assertEquals("dark_slate", s.themePreset)
        assertTrue(s.materialYouEnabled)
        assertTrue(s.onboardingCompleted)
        assertEquals("Phonk,Bollywood", s.preferredGenres)
        assertEquals("IN", s.contentCountry)
        assertTrue(s.hidePodcasts)
    }

    @Test
    fun decodesBrowseStripeColorAndLyricsWordTimestamps() {
        val browseRaw = """
            {
              "kind": "browse",
              "id": "FEmusic_moods_and_genres_category",
              "title": "Chill",
              "params": "abc",
              "stripeColor": 4291681337
            }
        """.trimIndent()
        val browse = MetroJson.decodeFromString(YTItem.serializer(), browseRaw) as YTItem.Browse
        assertEquals(4291681337L, browse.stripeColor)

        val lyrRaw = """
            {
              "songId": "song_123",
              "provider": "BetterLyrics",
              "timingKind": "WordSynced",
              "lines": [
                {
                  "time": 12500,
                  "endTime": 15000,
                  "text": "Hello world",
                  "agent": "v1",
                  "words": [
                    { "text": "Hello", "startTime": 12.5, "endTime": 13.4, "hasTrailingSpace": true },
                    { "text": "world", "startTime": 13.4, "endTime": 15.0, "hasTrailingSpace": false }
                  ]
                }
              ]
            }
        """.trimIndent()
        val lyr = MetroJson.decodeFromString(LyricsPayloadDto.serializer(), lyrRaw)
        assertEquals(1, lyr.lines.size)
        val line = lyr.lines[0]
        assertEquals("v1", line.agent)
        assertEquals(15000L, line.endTime)
        val words = line.words!!
        assertEquals(12500L, words[0].startTimeMs)
        assertEquals(13400L, words[0].endTimeMs)
        assertEquals(15000L, words[1].endTimeMs)
    }
}
