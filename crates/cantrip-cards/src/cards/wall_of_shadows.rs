use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Prevent all damage that would be dealt to this creature by creatures it's blocking." (CR 615.1).
fn prevent_all_damage_would_be_applies(q: &dyn Query, asker: &Asker, e: &DamageEvent) -> bool {
    let (source, target) = (e.source, &e.target);
    q.chars(source).is(CardType::Creature)
        && q.creatures_blocked_by(asker.source).contains(&source)
        && matches!(*target, Target::Object(o) if asker.source == o)
}

/// The spells and abilities that can target only Walls, by name (RX-10 in `docs/rules-exceptions.md`: the owner's design for
/// this archaic templating is an explicit list, not a reading of target filters). Each is checked against its card's text:
/// every target of each is a Wall, and a Wall is all it can target.
///
/// A card implemented later whose spell or ability can target only Walls must be added here;
/// `only_walls_list_is_complete` (`tests` below) fails for an implemented card whose text targets a Wall and is in neither
/// this list nor `NOT_ONLY_WALLS`. Chaos Charm is not here: its other modes target other things (ruling 2004-10-04).
static ONLY_WALLS: [Targeter; 13] = [
    Targeter::ability(&super::ali_baba::CARD, "{R}: Tap target Wall."),
    Targeter::ability(&super::dwarven_demolition_team::CARD, "{T}: Destroy target Wall."),
    Targeter::ability(&super::blaster_mage::CARD, "{R}, {T}, Discard a card: Destroy target Wall."),
    Targeter::ability(&super::goblin_masons::CARD, "When this creature dies, destroy target Wall."),
    Targeter::ability(&super::goblin_digging_team::CARD, "{T}, Sacrifice this creature: Destroy target Wall."),
    Targeter::ability(&super::fifty_feet_of_rope::CARD, "Climb Over \u{2014} {T}: Target Wall can't block this turn."),
    // "Enchant Wall": an Aura spell targets what it enchants (CR 303.4a, 303.4f).
    Targeter::spell(&super::animate_wall::CARD),
    Targeter::spell(&super::glyph_of_destruction::CARD),
    Targeter::spell(&super::glyph_of_doom::CARD),
    Targeter::spell(&super::glyph_of_life::CARD),
    Targeter::spell(&super::glyph_of_reincarnation::CARD),
    Targeter::spell(&super::tunnel::CARD),
    Targeter::spell(&super::word_of_blasting::CARD),
];

/// "This creature can't be the target of spells that can target only Walls or of abilities that can target only Walls."
/// (CR 115.1, 604.1). Glyph of Delusion is not refused: of its two targets, "target creature that target Wall blocked this
/// turn" is any creature, so the spell can target a non-Wall (the ruling of 2004-10-04: a spell that can target a non-Wall is
/// not "a spell that can target only Walls").
fn only_walls(q: &dyn LayerQuery, _: ObjectId, asker: &Asker, _: &Chars) -> bool {
    Targeter::any(&ONLY_WALLS, q, asker)
}

/// The names of the implemented cards whose text targets a Wall and which are not on the list above, with why.
#[cfg(test)]
static NOT_ONLY_WALLS: [(&str, &str); 3] = [
    (
        "Glyph of Delusion",
        "its second target is any creature that the Wall blocked, so the spell can target a non-Wall (ruling 2004-10-04)",
    ),
    ("Tower of Coireall", "its target is any creature; \"Walls\" only names what that creature can't be blocked by"),
    ("Welcome to . . .", "its targets are noncreature artifacts, which the ability only then makes Walls"),
];

/// The cards of `ONLY_WALLS`, for the completeness test.
#[cfg(test)]
fn only_walls_cards() -> [&'static CardDef; 13] {
    [
        &super::ali_baba::CARD,
        &super::dwarven_demolition_team::CARD,
        &super::blaster_mage::CARD,
        &super::goblin_masons::CARD,
        &super::goblin_digging_team::CARD,
        &super::fifty_feet_of_rope::CARD,
        &super::animate_wall::CARD,
        &super::glyph_of_destruction::CARD,
        &super::glyph_of_doom::CARD,
        &super::glyph_of_life::CARD,
        &super::glyph_of_reincarnation::CARD,
        &super::tunnel::CARD,
        &super::word_of_blasting::CARD,
    ]
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all damage that would be dealt to this creature by creatures it's blocking",
        applies: prevent_all_damage_would_be_applies,
        amount: PreventionAmount::All,
        then: None,
    }],
    targeting_rules: &[TargetingRule { kind: TargetingRuleKind::Forbid(only_walls), applies: targets::is_rule_source }],
    ..oracle::WALL_OF_SHADOWS
};

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether `text` (an Oracle text) has a spell or ability that targets a Wall: "target" and then "Wall" or "Walls" in the
    /// same sentence, or "Enchant Wall" - "non-Wall" and "other than Wall" are not it.
    fn targets_a_wall(text: &str) -> bool {
        let text = text.to_lowercase().replace('\u{2019}', "'");
        text.split(['.', '\n']).any(|sentence| {
            sentence.contains("enchant wall")
                || sentence.match_indices("target").any(|(i, _)| {
                    sentence[i..].split(|c: char| !(c.is_alphanumeric() || c == '-')).any(|w| w == "wall" || w == "walls")
                })
        })
    }

    /// Every implemented card whose text targets a Wall is in `ONLY_WALLS` (its spell or ability can target only Walls) or in
    /// `NOT_ONLY_WALLS` with its reason: a card implemented later is refused by Wall of Shadows only once somebody has decided.
    #[test]
    fn only_walls_list_is_complete() {
        let listed = only_walls_cards();
        assert_eq!(listed.len(), ONLY_WALLS.len(), "only_walls_cards() names the cards of ONLY_WALLS, entry for entry");
        let mut unlisted = Vec::new();
        let mut found = 0;
        for card in crate::all() {
            if card.name == "Wall of Shadows" || !targets_a_wall(card.text) {
                continue;
            }
            found += 1;
            let known = listed.iter().any(|c| std::ptr::eq(*c, card)) || NOT_ONLY_WALLS.iter().any(|(n, _)| *n == card.name);
            if !known {
                unlisted.push(card.name);
            }
        }
        assert!(found >= listed.len(), "the text search found {found} cards, fewer than the {} listed", listed.len());
        assert!(unlisted.is_empty(), "these cards target a Wall; add each to ONLY_WALLS or NOT_ONLY_WALLS (with a reason) in wall_of_shadows.rs: {unlisted:?}");
    }
}
