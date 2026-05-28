use rand::Rng;
use rand::seq::SliceRandom;
use log::error;
use crate::data;
use crate::data::ALIAS_PATTERNS;
use crate::error::WordListsError;

fn normalize_persian(text: &str) -> String {
    text.replace('ك', "ک").replace('ي', "ی")
}

fn are_compatible(words: &[&str]) -> bool {
    for i in 0..words.len() {
        for j in (i + 1)..words.len() {
            if let Some(incompatible) = data::get_incompatible_pairs(words[i]) {
                if incompatible.contains(&words[j]) {
                    return false;
                }
            }
            if let Some(incompatible) = data::get_incompatible_pairs(words[j]) {
                if incompatible.contains(&words[i]) {
                    return false;
                }
            }
        }
    }
    true
}

pub fn get_word(category: &str) -> Result<&'static str, WordListsError> {
    let words = data::get_words_by_category(category)
        .ok_or_else(|| {
            let err = WordListsError::UnknownCategory(
                category.to_string(),
                get_categories().join(", "),
            );
            error!("get_word: {:?}", err);
            err
        })?;
    let mut rng = rand::thread_rng();
    Ok(words.choose(&mut rng).unwrap())
}

pub fn get_words(category: &str, count: usize, unique: bool) -> Result<Vec<&'static str>, WordListsError> {
    if count == 0 {
        let err = WordListsError::InvalidCount(count);
        error!("get_words: {:?}", err);
        return Err(err);
    }
    let pool = data::get_words_by_category(category)
        .ok_or_else(|| {
            let err = WordListsError::UnknownCategory(
                category.to_string(),
                get_categories().join(", "),
            );
            error!("get_words: {:?}", err);
            err
        })?;
    let mut rng = rand::thread_rng();
    if unique {
        if count > pool.len() {
            let err = WordListsError::TooManyUniqueRequested {
                requested: count,
                category: category.to_string(),
                available: pool.len(),
            };
            error!("get_words: {:?}", err);
            return Err(err);
        }
        let mut shuffled: Vec<&&str> = pool.iter().collect();
        shuffled.shuffle(&mut rng);
        Ok(shuffled[..count].iter().map(|&&s| s).collect())
    } else {
        Ok((0..count).map(|_| *pool.choose(&mut rng).unwrap()).collect())
    }
}

pub fn get_random_word() -> (&'static str, &'static str) {
    let categories = get_categories();
    let mut rng = rand::thread_rng();
    let category = *categories.choose(&mut rng).unwrap();
    let words = data::get_words_by_category(category).unwrap();
    let word = *words.choose(&mut rng).unwrap();
    (category, word)
}

pub fn get_alias(pattern: &[&str], separator: &str) -> Result<String, WordListsError> {
    if pattern.is_empty() {
        let err = WordListsError::EmptyPattern;
        error!("get_alias: {:?}", err);
        return Err(err);
    }
    let mut parts = Vec::with_capacity(pattern.len());
    for cat in pattern {
        parts.push(get_word(cat)?);
    }
    Ok(parts.join(separator))
}

pub fn get_random_alias(separator: &str) -> Result<String, WordListsError> {
    let max_retries = 50;
    let mut rng = rand::thread_rng();
    for _ in 0..max_retries {
        let chosen_pattern = ALIAS_PATTERNS.choose(&mut rng).unwrap();
        let mut alias_parts = Vec::with_capacity(chosen_pattern.len());
        for &pool_name in *chosen_pattern {
            let categories = data::get_alias_pool(pool_name).unwrap();
            let category = *categories.choose(&mut rng).unwrap();
            alias_parts.push(get_word(category)?);
        }
        if are_compatible(&alias_parts) {
            return Ok(alias_parts.join(separator));
        }
    }
    let err = WordListsError::RetryExhausted(max_retries);
    error!("get_random_alias: {:?}", err);
    Err(err)
}

pub fn get_themed_alias(theme: &'static str, separator: &str) -> Result<String, WordListsError> {
    let max_retries = 50;
    let (pools_list, patterns) = data::get_theme(theme)
        .ok_or_else(|| {
            let err = WordListsError::UnknownTheme(theme.to_string());
            error!("get_themed_alias: {:?}", err);
            err
        })?;
    let mut rng = rand::thread_rng();
    for _ in 0..max_retries {
        let pattern = *patterns.choose(&mut rng).unwrap();
        let mut alias_parts = Vec::with_capacity(pattern.len());
        for &pool_key in pattern {
            let categories = pools_list.iter().find(|(k, _)| *k == pool_key).map(|(_, cats)| *cats).unwrap();
            let category = *categories.choose(&mut rng).unwrap();
            alias_parts.push(get_word(category)?);
        }
        if are_compatible(&alias_parts) {
            return Ok(alias_parts.join(separator));
        }
    }
    let err = WordListsError::RetryExhausted(max_retries);
    error!("get_themed_alias: {:?}", err);
    Err(err)
}

pub fn get_premium_alias(separator: &str, premium_chance: f64) -> Result<String, WordListsError> {
    let max_retries = 50;
    let mut rng = rand::thread_rng();

    const POOL_TO_PREMIUM: &[(&str, &str)] = &[
        ("descriptors", "adjectives"),
        ("objects", "animals"),
        ("concepts", "nature"),
    ];

    for _ in 0..max_retries {
        let chosen_pattern = ALIAS_PATTERNS.choose(&mut rng).unwrap();
        let mut alias_parts = Vec::with_capacity(chosen_pattern.len());

        let premium_eligible_indices: Vec<usize> = chosen_pattern
            .iter()
            .enumerate()
            .filter(|(_, &pool)| POOL_TO_PREMIUM.iter().any(|(p, _)| *p == pool))
            .map(|(i, _)| i)
            .collect();

        let forced_premium_index = if premium_chance >= 1.0 && !premium_eligible_indices.is_empty() {
            Some(premium_eligible_indices[rng.gen_range(0..premium_eligible_indices.len())])
        } else {
            None
        };

        for (idx, &pool_name) in chosen_pattern.iter().enumerate() {
            let categories = data::get_alias_pool(pool_name).unwrap();
            let category = if Some(idx) == forced_premium_index {
                POOL_TO_PREMIUM
                    .iter()
                    .find(|(p, _)| *p == pool_name)
                    .map(|(_, cat)| *cat)
                    .unwrap()
            } else {
                *categories.choose(&mut rng).unwrap()
            };

            if rng.gen::<f64>() < premium_chance {
                if let Some(premium) = data::get_premium_words(category) {
                    alias_parts.push(*premium.choose(&mut rng).unwrap());
                    continue;
                }
            }
            alias_parts.push(get_word(category)?);
        }
        if are_compatible(&alias_parts) {
            return Ok(alias_parts.join(separator));
        }
    }
    let err = WordListsError::RetryExhausted(max_retries);
    error!("get_premium_alias: {:?}", err);
    Err(err)
}

pub fn get_alias_by_length(length: usize, separator: &str) -> Result<String, WordListsError> {
    if length < 2 || length > 5 {
        let err = WordListsError::InvalidLength(length);
        error!("get_alias_by_length: {:?}", err);
        return Err(err);
    }
    let max_retries = 50;
    let pool_names: Vec<&str> = data::ALIAS_COMPONENT_POOLS.iter().map(|(name, _)| *name).collect();
    let mut rng = rand::thread_rng();
    for _ in 0..max_retries {
        let pattern: Vec<&str> = (0..length).map(|_| *pool_names.choose(&mut rng).unwrap()).collect();
        let mut alias_parts = Vec::with_capacity(length);
        for &pool_name in &pattern {
            let categories = data::get_alias_pool(pool_name).unwrap();
            let category = *categories.choose(&mut rng).unwrap();
            alias_parts.push(get_word(category)?);
        }
        if are_compatible(&alias_parts) {
            return Ok(alias_parts.join(separator));
        }
    }
    let err = WordListsError::RetryExhausted(max_retries);
    error!("get_alias_by_length: {:?}", err);
    Err(err)
}

pub fn get_categories() -> Vec<&'static str> {
    vec![
        "fruits", "adjectives", "nature", "animals", "colors", "food",
        "emotions", "places", "sports", "professions", "body_parts",
        "household", "weather", "greetings", "positive_phrases"
    ]
}

pub fn get_category_info() -> Vec<(&'static str, usize)> {
    get_categories().into_iter().map(|cat| {
        let count = data::get_words_by_category(cat).map(|w| w.len()).unwrap_or(0);
        (cat, count)
    }).collect()
}

pub fn search_word(query: &str) -> Vec<(&'static str, Vec<&'static str>)> {
    let query = query.trim();
    if query.is_empty() {
        return vec![];
    }
    let normalized_query = normalize_persian(query);
    let mut results = Vec::new();
    for cat in get_categories() {
        if let Some(words) = data::get_words_by_category(cat) {
            let matches: Vec<&str> = words.iter()
                .filter(|w| normalize_persian(w).contains(&normalized_query))
                .copied()
                .collect();
            if !matches.is_empty() {
                results.push((cat, matches));
            }
        }
    }
    results
}

pub fn get_word_count(category: Option<&str>) -> Result<usize, WordListsError> {
    match category {
        Some(cat) => {
            let words = data::get_words_by_category(cat)
                .ok_or_else(|| {
                    let err = WordListsError::UnknownCategory(
                        cat.to_string(),
                        get_categories().join(", "),
                    );
                    error!("get_word_count: {:?}", err);
                    err
                })?;
            Ok(words.len())
        }
        None => {
            let total: usize = get_categories().iter()
                .filter_map(|c| data::get_words_by_category(c))
                .map(|w| w.len())
                .sum();
            Ok(total)
        }
    }
}

pub fn get_alias_combination_count() -> u64 {
    let pool_counts: Vec<(&str, u64)> = data::ALIAS_COMPONENT_POOLS.iter().map(|(name, cats)| {
        let total: u64 = cats.iter()
            .filter_map(|c| data::get_words_by_category(c))
            .map(|w| w.len() as u64)
            .sum();
        (*name, total)
    }).collect();

    let mut total_combinations = 0u64;
    for pattern in ALIAS_PATTERNS {
        let mut product = 1u64;
        for &pool_name in *pattern {
            if let Some((_, count)) = pool_counts.iter().find(|(n, _)| *n == pool_name) {
                product = product.saturating_mul(*count);
            }
        }
        total_combinations = total_combinations.saturating_add(product);
    }
    total_combinations
}
