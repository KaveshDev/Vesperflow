package com.kavesh.metrowave.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.GraphicEq
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.kavesh.metrowave.model.YTItem
import com.kavesh.metrowave.ui.components.ArtworkThumb
import com.kavesh.metrowave.viewmodel.MetrowaveUiState
import com.kavesh.metrowave.viewmodel.MetrowaveViewModel

private data class CountryOption(val code: String, val name: String)

private val COUNTRIES = listOf(
    CountryOption("US", "United States"),
    CountryOption("IN", "India"),
    CountryOption("GB", "United Kingdom"),
    CountryOption("CA", "Canada"),
    CountryOption("AU", "Australia"),
    CountryOption("DE", "Germany"),
    CountryOption("FR", "France"),
    CountryOption("JP", "Japan"),
    CountryOption("KR", "South Korea"),
    CountryOption("BR", "Brazil"),
    CountryOption("MX", "Mexico"),
    CountryOption("ID", "Indonesia"),
    CountryOption("ES", "Spain"),
    CountryOption("IT", "Italy"),
    CountryOption("NL", "Netherlands"),
    CountryOption("SE", "Sweden"),
    CountryOption("ZA", "South Africa"),
    CountryOption("AE", "United Arab Emirates"),
)

private val GENRES_AND_MOODS = listOf(
    "Phonk",
    "Chill",
    "Hip-Hop",
    "Bollywood",
    "Lofi",
    "Pop",
    "Workout",
    "Rock",
    "R&B",
    "Electronic",
    "Indie",
    "Punjabi",
    "K-Pop",
    "Metal",
    "Jazz",
    "Classical",
    "Late Night",
    "Party",
)

private fun curatedSeedSuggestions(country: String, genres: List<String>): List<String> {
    val out = mutableListOf<String>()
    if (country == "IN" || genres.any { it.equals("Bollywood", true) || it.equals("Punjabi", true) }) {
        out += listOf("Arijit Singh", "Diljit Dosanjh", "AP Dhillon", "Pritam", "Anirudh Ravichander")
    }
    if (genres.any { it.equals("Phonk", true) }) {
        out += listOf("Kordhell", "DVRST", "PlayaPhonk")
    }
    if (genres.any { it.equals("Hip-Hop", true) }) {
        out += listOf("Kendrick Lamar", "Travis Scott", "Drake", "Metro Boomin")
    }
    if (genres.any { it.equals("K-Pop", true) } || country == "KR") {
        out += listOf("BTS", "NewJeans", "Stray Kids")
    }
    if (genres.any { it.equals("Lofi", true) || it.equals("Chill", true) }) {
        out += listOf("Lofi Girl", "Joji", "Nujabes")
    }
    if (out.isEmpty()) {
        out += listOf("The Weeknd", "Taylor Swift", "Billie Eilish", "Coldplay", "Dua Lipa", "Tame Impala")
    }
    return out.distinct().take(8)
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun OnboardingScreen(
    state: MetrowaveUiState,
    vm: MetrowaveViewModel,
) {
    var step by remember { mutableIntStateOf(0) }
    var selectedCountry by remember {
        mutableStateOf(state.settings.contentCountry.ifBlank { "US" })
    }
    val selectedGenres = remember {
        mutableStateListOf<String>().apply {
            state.settings.preferredGenres
                .split(',')
                .map { it.trim() }
                .filter { it.isNotEmpty() }
                .forEach { add(it) }
        }
    }
    val selectedSeeds = remember {
        mutableStateListOf<YTItem>().apply {
            val raw = state.settings.favoriteSeedsJson.trim()
            if (raw.startsWith("[")) {
                runCatching {
                    val arr = org.json.JSONArray(raw)
                    for (i in 0 until arr.length()) {
                        val obj = arr.optJSONObject(i) ?: continue
                        val id = obj.optString("id")
                        val title = obj.optString("title")
                        if (id.isNotBlank() && title.isNotBlank()) {
                            val kind = obj.optString("kind")
                            val subtitle = obj.optString("subtitle")
                            val thumb = obj.optString("thumbnail").takeIf { it.isNotBlank() }
                            if (kind == "artist" || id.startsWith("UC")) {
                                add(
                                    YTItem.Artist(
                                        id = id,
                                        title = title,
                                        thumbnail = thumb,
                                        subscribers = subtitle.takeIf { it.isNotBlank() },
                                    ),
                                )
                            } else {
                                add(
                                    YTItem.Song(
                                        id = id,
                                        title = title,
                                        thumbnail = thumb,
                                        artists = if (subtitle.isNotBlank()) {
                                            listOf(com.kavesh.metrowave.model.ArtistTiny(name = subtitle))
                                        } else {
                                            emptyList()
                                        },
                                    ),
                                )
                            }
                        }
                    }
                }
            }
        }
    }
    var seedQuery by remember { mutableStateOf("") }

    Surface(
        modifier = Modifier.fillMaxSize(),
        color = MaterialTheme.colorScheme.background,
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .statusBarsPadding()
                .navigationBarsPadding()
                .padding(horizontal = 20.dp, vertical = 14.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(
                    imageVector = Icons.Default.GraphicEq,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.primary,
                    modifier = Modifier.size(26.dp),
                )
                Spacer(Modifier.width(10.dp))
                Text(
                    text = "Welcome to Metrowave",
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.Bold,
                    modifier = Modifier.weight(1f),
                )
                TextButton(onClick = { vm.skipOnboarding() }) {
                    Text("Skip")
                }
            }

            Spacer(Modifier.height(8.dp))
            LinearProgressIndicator(
                progress = { (step + 1) / 3f },
                modifier = Modifier.fillMaxWidth().height(4.dp).clip(CircleShape),
            )
            Spacer(Modifier.height(18.dp))

            when (step) {
                0 -> {
                    Text(
                        text = "Where are you listening from?",
                        style = MaterialTheme.typography.headlineSmall,
                        fontWeight = FontWeight.Bold,
                    )
                    Spacer(Modifier.height(6.dp))
                    Text(
                        text = "We use your country to tailor charts, local hits, and YouTube Music recommendations.",
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Spacer(Modifier.height(16.dp))
                    LazyColumn(
                        modifier = Modifier.weight(1f),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                        contentPadding = PaddingValues(bottom = 16.dp),
                    ) {
                        items(COUNTRIES, key = { it.code }) { c ->
                            val isSelected = selectedCountry == c.code
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clip(RoundedCornerShape(12.dp))
                                    .background(
                                        if (isSelected) MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.45f)
                                        else MaterialTheme.colorScheme.surfaceContainerHigh,
                                    )
                                    .border(
                                        width = if (isSelected) 1.5.dp else 0.dp,
                                        color = if (isSelected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.surfaceContainerHigh,
                                        shape = RoundedCornerShape(12.dp),
                                    )
                                    .clickable { selectedCountry = c.code }
                                    .padding(horizontal = 16.dp, vertical = 14.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Text(
                                    text = c.code,
                                    style = MaterialTheme.typography.labelLarge,
                                    color = MaterialTheme.colorScheme.primary,
                                    fontWeight = FontWeight.Bold,
                                    modifier = Modifier.width(36.dp),
                                )
                                Text(
                                    text = c.name,
                                    style = MaterialTheme.typography.bodyLarge,
                                    modifier = Modifier.weight(1f),
                                )
                                if (isSelected) {
                                    Icon(
                                        Icons.Default.Check,
                                        contentDescription = "Selected",
                                        tint = MaterialTheme.colorScheme.primary,
                                    )
                                }
                            }
                        }
                    }
                }

                1 -> {
                    Text(
                        text = "What moods & genres do you vibe with?",
                        style = MaterialTheme.typography.headlineSmall,
                        fontWeight = FontWeight.Bold,
                    )
                    Spacer(Modifier.height(6.dp))
                    Text(
                        text = "Pick as many as you like. These shape your Quick Picks and search ranking.",
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Spacer(Modifier.height(16.dp))
                    LazyColumn(modifier = Modifier.weight(1f)) {
                        item {
                            FlowRow(
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                                verticalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                GENRES_AND_MOODS.forEach { genre ->
                                    val selected = selectedGenres.contains(genre)
                                    FilterChip(
                                        selected = selected,
                                        onClick = {
                                            if (selected) selectedGenres.remove(genre)
                                            else selectedGenres.add(genre)
                                        },
                                        label = { Text(genre) },
                                        leadingIcon = if (selected) {
                                            { Icon(Icons.Default.Check, contentDescription = null, modifier = Modifier.size(16.dp)) }
                                        } else null,
                                    )
                                }
                            }
                        }
                    }
                }

                else -> {
                    Text(
                        text = "Pick some songs or artists you love",
                        style = MaterialTheme.typography.headlineSmall,
                        fontWeight = FontWeight.Bold,
                    )
                    Spacer(Modifier.height(6.dp))
                    Text(
                        text = "Tap a suggestion or search YouTube Music to seed your initial radio & home feed.",
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Spacer(Modifier.height(12.dp))
                    OutlinedTextField(
                        value = seedQuery,
                        onValueChange = { seedQuery = it },
                        placeholder = { Text("Search songs or artists...") },
                        leadingIcon = { Icon(Icons.Default.Search, contentDescription = null) },
                        singleLine = true,
                        shape = RoundedCornerShape(24.dp),
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                        keyboardActions = KeyboardActions(onSearch = { vm.searchOnboardingSeeds(seedQuery) }),
                        modifier = Modifier.fillMaxWidth(),
                    )
                    Spacer(Modifier.height(10.dp))

                    val suggestions = remember(selectedCountry, selectedGenres.toList()) {
                        curatedSeedSuggestions(selectedCountry, selectedGenres)
                    }
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        suggestions.forEach { name ->
                            FilterChip(
                                selected = selectedSeeds.any { it.itemTitle.equals(name, ignoreCase = true) },
                                onClick = {
                                    seedQuery = name
                                    vm.searchOnboardingSeeds(name)
                                },
                                label = { Text(name) },
                            )
                        }
                    }
                    Spacer(Modifier.height(10.dp))

                    if (selectedSeeds.isNotEmpty()) {
                        Text(
                            text = "Selected (${selectedSeeds.size}): ${selectedSeeds.joinToString(", ") { it.itemTitle }}",
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.primary,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Spacer(Modifier.height(8.dp))
                    }

                    Box(modifier = Modifier.weight(1f)) {
                        if (state.onboardingSearching) {
                            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                                CircularProgressIndicator()
                            }
                        } else {
                            LazyColumn(
                                verticalArrangement = Arrangement.spacedBy(6.dp),
                                contentPadding = PaddingValues(bottom = 12.dp),
                            ) {
                                items(state.onboardingSearchResults, key = { "${it.itemId}_${it.itemTitle}" }) { item ->
                                    val picked = selectedSeeds.any { it.itemId == item.itemId }
                                    Row(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .clip(RoundedCornerShape(10.dp))
                                            .background(
                                                if (picked) MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.4f)
                                                else MaterialTheme.colorScheme.surfaceContainerHigh,
                                            )
                                            .clickable {
                                                if (picked) selectedSeeds.removeAll { it.itemId == item.itemId }
                                                else selectedSeeds.add(item)
                                            }
                                            .padding(10.dp),
                                        verticalAlignment = Alignment.CenterVertically,
                                    ) {
                                        ArtworkThumb(
                                            url = item.itemThumb,
                                            contentDescription = item.itemTitle,
                                            modifier = Modifier.size(44.dp),
                                        )
                                        Spacer(Modifier.width(12.dp))
                                        Column(Modifier.weight(1f)) {
                                            Text(item.itemTitle, maxLines = 1, overflow = TextOverflow.Ellipsis, fontWeight = FontWeight.Medium)
                                            Text(
                                                item.itemSubtitle,
                                                style = MaterialTheme.typography.bodySmall,
                                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis,
                                            )
                                        }
                                        if (picked) {
                                            Icon(Icons.Default.Check, contentDescription = "Picked", tint = MaterialTheme.colorScheme.primary)
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Spacer(Modifier.height(12.dp))
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                if (step > 0) {
                    OutlinedButton(
                        onClick = { step -= 1 },
                        modifier = Modifier.weight(1f),
                    ) { Text("Back") }
                }
                Button(
                    onClick = {
                        if (step < 2) {
                            step += 1
                        } else {
                            vm.saveOnboarding(
                                country = selectedCountry,
                                genres = selectedGenres.toList(),
                                seeds = selectedSeeds.toList(),
                                completed = true,
                            )
                        }
                    },
                    modifier = Modifier.weight(1f),
                ) {
                    Text(if (step < 2) "Next" else "Finish")
                }
            }
        }
    }
}
