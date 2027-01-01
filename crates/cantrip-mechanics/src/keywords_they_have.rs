//! "This creature has flying as long as [something] has flying. The same is true for first strike, trample, hexproof, ...": what others
//! have of a text's list of keyword abilities, for the texts that give those abilities, put counters of them or count them. A variant
//! of a listed ability is found with it, as that variant (the 2020-01-24 rulings on Odric, Lunarch Marshal, Majestic Myriarch and
//! Soulflayer, among others): "hexproof from [quality]" with hexproof (CR 702.11d), "trample over planeswalkers" with trample (CR
//! 702.19c). A new variant of a keyword is added here, once (`with_variants`). The list is the card's; a landwalk in it is exactly that
//! one, and "landwalk" is `Keywords::LANDWALKS`. Protection is no keyword of a list (`protection::gain_every_protection_of`).

use cantrip_api::*;

/// What a text's list of keywords finds: the keywords, and what the hexproof among them is from.
#[derive(Clone, Copy)]
pub struct KeywordsTheyHave {
    keywords: Keywords,
    hexproof_from: HexproofFrom,
}

impl KeywordsTheyHave {
    const NONE: KeywordsTheyHave = KeywordsTheyHave { keywords: Keywords::NONE, hexproof_from: HexproofFrom::NONE };

    fn and(self, other: KeywordsTheyHave) -> KeywordsTheyHave {
        KeywordsTheyHave { keywords: Keywords(self.keywords.0 | other.keywords.0), hexproof_from: self.hexproof_from.and(other.hexproof_from) }
    }

    /// Whether none of them was found.
    pub fn is_empty(self) -> bool {
        self.keywords == Keywords::NONE && self.hexproof_from.is_empty()
    }

    /// The keyword counters that give what was found (CR 122.1b), in the order of the text's list, `printed`: one of each, each variant's
    /// its own after its keyword's (the 2020-06-23 ruling on Kathril, Aspect Warper).
    pub fn counters(self, printed: &[Keyword]) -> Vec<CounterKind> {
        let found = |keyword: Keyword, kind: CounterKind| match kind.keyword() {
            Some(given) => with_variants(Keywords::of(&[keyword])).has(given) && self.keywords.has(given),
            None => keyword == Keyword::Hexproof && kind.hexproof_from().is_some_and(|quality| self.hexproof_from.has(quality)),
        };
        printed.iter().flat_map(|&keyword| CounterKind::KEYWORDS.into_iter().filter(move |&kind| found(keyword, kind))).collect()
    }
}

/// The `listed` keywords with the variants of them that are keywords of their own; "hexproof from [quality]" is none
/// (`Chars::hexproof_from`).
fn with_variants(listed: Keywords) -> Keywords {
    if listed.has(Keyword::Trample) { listed.with(Keyword::TrampleOverPlaneswalkers) } else { listed }
}

/// Of the `listed` keywords and their variants, those an object with the characteristics `theirs` has.
pub fn listed_of(theirs: &Chars, listed: Keywords) -> KeywordsTheyHave {
    KeywordsTheyHave {
        keywords: Keywords(theirs.keywords.0 & with_variants(listed).0),
        hexproof_from: if listed.has(Keyword::Hexproof) { theirs.hexproof_from } else { HexproofFrom::NONE },
    }
}

/// "This has flying as long as [an object] has flying. The same is true for ..." (CR 613.1f) inside a static ability's
/// `StaticDef::apply`: what the object with the characteristics `theirs` has of `listed`, added to `chars` in layer 6. Soulflayer,
/// Escaped Shapeshifter, Death-Mask Duplicant and `protection::gain_its_keywords` use it.
pub fn has_those_of(theirs: &Chars, listed: Keywords, chars: &mut Chars) {
    let found = listed_of(theirs, listed);
    chars.keywords = Keywords(chars.keywords.0 | found.keywords.0);
    chars.hexproof_from = chars.hexproof_from.and(found.hexproof_from);
}

/// What the creatures `player` controls have of `listed`, read now: "if you control a creature with flying. The same is true for ..."
/// (CR 608.2h).
pub fn of_creatures_controlled_by(q: &dyn Query, player: PlayerId, listed: Keywords) -> KeywordsTheyHave {
    q.permanents_of(player)
        .into_iter()
        .map(|id| q.chars(id))
        .filter(|c| c.is(CardType::Creature))
        .fold(KeywordsTheyHave::NONE, |all, c| all.and(listed_of(&c, listed)))
}

/// What the creature cards in `player`'s graveyard have of `listed`, read now (CR 404.1, 608.2h): "if a creature card in your graveyard has
/// flying". Bleeding Effect gives it to creatures and Kathril, Aspect Warper puts counters of it.
pub fn of_creature_cards_in_graveyard(q: &dyn Query, player: PlayerId, listed: Keywords) -> KeywordsTheyHave {
    q.graveyard_of(player)
        .iter()
        .map(|&card| q.chars(card))
        .filter(|c| c.is(CardType::Creature))
        .fold(KeywordsTheyHave::NONE, |all, c| all.and(listed_of(&c, listed)))
}

/// "`target` gains [those] until end of turn" (CR 611.2a, 613.1f), from the effect's source. A landwalk given so is the one a creature
/// has, no word of the source's text, so a text-changing effect on the source changes nothing of it (CR 612.2).
pub fn gain_until_end_of_turn(g: &mut dyn Game, source: ObjectId, target: ObjectId, found: KeywordsTheyHave) {
    instruction(g, |g| {
        if found.keywords != Keywords::NONE {
            g.add_effect(source, target, EffectKind::AddKeywords(found.keywords), Duration::EndOfTurn);
        }
        if !found.hexproof_from.is_empty() {
            g.add_effect(source, target, EffectKind::HexproofFrom(found.hexproof_from), Duration::EndOfTurn);
        }
    });
}
