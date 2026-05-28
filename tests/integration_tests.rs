use word_lists::error::WordListsError;
use std::collections::{HashSet, HashMap};
use word_lists::*;

#[cfg(test)]
mod data_integrity_tests {
    use super::*;

    fn has_duplicates(data: &[&str]) -> bool {
        let mut set = HashSet::new();
        for item in data {
            if !set.insert(item) {
                return true;
            }
        }
        false
    }

    #[test]
    fn all_word_lists_should_be_free_of_duplicates() {
        for (category, count) in get_category_info() {
            let words = data::get_words_by_category(category).unwrap();
            assert!(!has_duplicates(words), "Category '{}' contains duplicate words.", category);
            assert_eq!(words.len(), count);
        }
    }

    #[test]
    fn all_categories_in_special_lists_should_be_valid() {
        let valid_categories: HashSet<&str> = get_categories().into_iter().collect();

        for (category, _) in data::PREMIUM_WORDS {
            assert!(valid_categories.contains(category), "Invalid category '{}' in PREMIUM_WORDS", category);
        }

        for (_, category_list) in data::ALIAS_COMPONENT_POOLS {
            for category in *category_list {
                assert!(valid_categories.contains(category), "Invalid category '{}' in ALIAS_COMPONENT_POOLS", category);
            }
        }

        for (theme_name, pools, _) in data::THEMED_PATTERNS {
            for (_, category_list) in *pools {
                 for category in *category_list {
                    assert!(valid_categories.contains(category), "Invalid category '{}' in theme '{}'", category, theme_name);
                }
            }
        }
    }

    #[test]
    fn all_pool_names_in_patterns_should_be_valid() {
        let alias_pool_names: HashSet<&str> = data::ALIAS_COMPONENT_POOLS.iter().map(|(name, _)| *name).collect();
        for pattern in data::ALIAS_PATTERNS {
            for pool_name in *pattern {
                assert!(alias_pool_names.contains(pool_name), "Invalid pool name '{}' in ALIAS_PATTERNS", pool_name);
            }
        }

        for (theme_name, pools, patterns) in data::THEMED_PATTERNS {
            let theme_pool_names: HashSet<&str> = pools.iter().map(|(name, _)| *name).collect();
            for pattern in *patterns {
                for pool_name in *pattern {
                    assert!(theme_pool_names.contains(pool_name), "Invalid pool name '{}' in theme '{}'", pool_name, theme_name);
                }
            }
        }
    }
}


#[cfg(test)]
mod functional_tests {
    use super::*;

    #[test]
    fn test_get_word() {
        let word_result = get_word("fruits");
        assert!(word_result.is_ok());
        let word = word_result.unwrap();
        assert!(data::FRUITS.contains(&word));
    }

    #[test]
    fn test_get_word_unknown_category() {
        let word_result = get_word("nonexistent");
        assert!(word_result.is_err());
        match word_result.err().unwrap() {
            WordListsError::UnknownCategory(cat, _) => assert_eq!(cat, "nonexistent"),
            _ => panic!("Expected UnknownCategory error"),
        }
    }

    #[test]
    fn test_get_words_non_unique() {
        let words_result = get_words("animals", 5, false);
        assert!(words_result.is_ok());
        let words = words_result.unwrap();
        assert_eq!(words.len(), 5);
        for word in words {
             assert!(data::ANIMALS.contains(&word));
        }
    }

    #[test]
    fn test_get_words_unique() {
        let words_result = get_words("colors", 3, true);
        assert!(words_result.is_ok());
        let words = words_result.unwrap();
        assert_eq!(words.len(), 3);
        let unique_words: HashSet<_> = words.iter().collect();
        assert_eq!(unique_words.len(), 3);
    }

    #[test]
    fn test_get_words_invalid_count() {
        let words_result = get_words("sports", 0, false);
        assert!(words_result.is_err());
        match words_result.err().unwrap() {
            WordListsError::InvalidCount(count) => assert_eq!(count, 0),
            _ => panic!("Expected InvalidCount error"),
        }
    }

    #[test]
    fn test_get_words_too_many_unique() {
        let category = "weather";
        let available = data::WEATHER.len();
        let requested = available + 1;
        let words_result = get_words(category, requested, true);
        assert!(words_result.is_err());
        match words_result.err().unwrap() {
            WordListsError::TooManyUniqueRequested { requested: r, category: c, available: a } => {
                assert_eq!(r, requested);
                assert_eq!(c, category);
                assert_eq!(a, available);
            },
            _ => panic!("Expected TooManyUniqueRequested error"),
        }
    }

    #[test]
    fn test_get_random_word() {
        let (category, word) = get_random_word();
        let valid_categories = get_categories();
        assert!(valid_categories.contains(&category));
        let word_list = data::get_words_by_category(category).unwrap();
        assert!(word_list.contains(&word));
    }

    #[test]
    fn test_get_alias_success() {
        let pattern = &["adjectives", "animals"];
        let separator = "-";
        let alias_result = get_alias(pattern, separator);
        assert!(alias_result.is_ok());
        let alias = alias_result.unwrap();
        assert!(alias.contains(separator));
        let parts: Vec<&str> = alias.split(separator).collect();
        assert_eq!(parts.len(), 2);
        assert!(data::ADJECTIVES.contains(&parts[0]));
        assert!(data::ANIMALS.contains(&parts[1]));
    }

    #[test]
    fn test_get_alias_empty_pattern() {
        let alias_result = get_alias(&[], "-");
        assert!(alias_result.is_err());
        assert!(matches!(alias_result.err().unwrap(), WordListsError::EmptyPattern));
    }

    #[test]
    fn test_get_random_alias() {
        let separator = " ";
        let alias_result = get_random_alias(separator);
        assert!(alias_result.is_ok());
        let alias = alias_result.unwrap();
        assert!(!alias.is_empty());
        assert_eq!(alias.split(separator).count(), 3);
    }

    #[test]
    fn test_get_themed_alias() {
        let separator = "_";
        let alias_result = get_themed_alias("nature", separator);
        assert!(alias_result.is_ok());
        let alias = alias_result.unwrap();
        assert!(!alias.is_empty());
        assert_eq!(alias.split(separator).count(), 3);
    }

    #[test]
    fn test_get_themed_alias_unknown_theme() {
        let alias_result = get_themed_alias("fantasy", "_");
        assert!(alias_result.is_err());
        match alias_result.err().unwrap() {
            WordListsError::UnknownTheme(theme) => assert_eq!(theme, "fantasy"),
            _ => panic!("Expected UnknownTheme error"),
        }
    }

    #[test]
    fn test_get_premium_alias() {
        let all_premium_words: HashSet<&str> = data::PREMIUM_WORDS
            .iter()
            .flat_map(|(_, words)| *words)
            .cloned()
            .collect();

        let separator = "-";
        let alias_result = get_premium_alias(separator, 1.0);
        assert!(alias_result.is_ok());
        let alias = alias_result.unwrap();
        let parts: Vec<&str> = alias.split(separator).collect();
        let contains_premium = parts.iter().any(|&p| all_premium_words.contains(p));
        assert!(contains_premium, "Premium alias '{}' did not contain a premium word", alias);
    }

    #[test]
    fn test_get_alias_by_length() {
        for len in 2..=5 {
            let alias_result = get_alias_by_length(len, ".");
            assert!(alias_result.is_ok(), "Failed for length {}", len);
            let alias = alias_result.unwrap();
            assert_eq!(alias.split('.').count(), len, "Incorrect parts for length {}", len);
        }
    }

    #[test]
    fn test_get_alias_by_length_invalid() {
        for len in [0, 1, 6] {
            let alias_result = get_alias_by_length(len, ".");
            assert!(alias_result.is_err(), "Should have failed for length {}", len);
            match alias_result.err().unwrap() {
                WordListsError::InvalidLength(l) => assert_eq!(l, len),
                _ => panic!("Expected InvalidLength error for length {}", len),
            }
        }
    }

    #[test]
    fn test_get_categories() {
        let categories = get_categories();
        assert!(!categories.is_empty());
        assert!(categories.contains(&"professions"));
        assert!(categories.contains(&"places"));
    }

    #[test]
    fn test_get_category_info() {
        let info = get_category_info();
        assert!(!info.is_empty());
        let info_map: HashMap<_, _> = info.into_iter().collect();
        assert_eq!(*info_map.get("fruits").unwrap(), data::FRUITS.len());
        assert_eq!(*info_map.get("body_parts").unwrap(), data::BODY_PARTS.len());
    }

    #[test]
    fn test_search_word() {
        let results = search_word("سیب");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].0, "fruits");
        assert_eq!(results[0].1, vec!["سیب"]);

        let results_partial = search_word("در");
        assert!(results_partial.len() > 1);
        let nature_results = results_partial.iter().find(|(cat, _)| *cat == "nature").unwrap();
        assert!(nature_results.1.contains(&"درخت"));
        let greetings_results = results_partial.iter().find(|(cat, _)| *cat == "greetings").unwrap();
        assert!(greetings_results.1.contains(&"درود"));

        let results_norm = search_word("چلوکباب");
        let results_norm_arabic_k = search_word("چلوكباب");
        assert!(!results_norm.is_empty());
        assert_eq!(results_norm, results_norm_arabic_k);

        let results_none = search_word("كلمه‌ناموجود");
        assert!(results_none.is_empty());

        let results_empty = search_word("  ");
        assert!(results_empty.is_empty());
    }

    #[test]
    fn test_get_word_count() {
        let count_places = get_word_count(Some("places"));
        assert!(count_places.is_ok());
        assert_eq!(count_places.unwrap(), data::PLACES.len());

        let total_count_result = get_word_count(None);
        assert!(total_count_result.is_ok());
        let total_count = total_count_result.unwrap();
        let manually_calculated_total: usize = get_category_info().iter().map(|(_, count)| count).sum();
        assert_eq!(total_count, manually_calculated_total);
        assert!(total_count > data::PLACES.len());

        let count_err = get_word_count(Some("nonexistent"));
        assert!(count_err.is_err());
    }

    #[test]
    fn test_get_alias_combination_count() {
        let combinations = get_alias_combination_count();
        assert!(combinations > 40_000_000);
    }
}
