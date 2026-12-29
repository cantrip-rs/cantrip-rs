use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Artifact, creature, or non-Aura enchantment card with mana value 3 or less from your graveyard" (CR 115.1, 202.3): "non-Aura" is
/// about the enchantment alone, so an artifact or creature card that is an Aura as well is a legal target.
fn small_artifact_creature_or_non_aura_enchantment_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    let chars = q.chars(id);
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Artifact, CardType::Creature, CardType::Enchantment])
        && q.mana_value(id) <= 3
        && (chars.is(CardType::Artifact) || chars.is(CardType::Creature) || !chars.has_subtype(q.words(asker.source).subtype(Subtype::Aura)))
}

/// "It's a 1/1 Spirit creature with flying in addition to its other types" (CR 611.2e, 205.1b, 613.4b): what the card enters as, for as
/// long as it is that object (CR 611.2a, 400.7). The subtype is read through the words of the ability (CR 612.1).
static AS_A_FLYING_SPIRIT: EntersAs = EntersAs {
    adds_types: TypeSet::of(&[CardType::Creature]),
    subtypes: &[Subtype::Spirit],
    power_toughness: Some((1, 1)),
    keywords: Keywords::of(&[Keyword::Flying]),
    ..EntersAs::NONE
};

/// "Return up to one target ... card ... to the battlefield with a finality counter on it. It's a 1/1 Spirit creature with flying in
/// addition to its other types." (CR 122.6, 611.2e): nothing with no target, or if it is no longer legal (CR 608.2b).
fn return_it_with_finality(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_all_onto_battlefield_becoming(&[(card, item.controller)], item, &AS_A_FLYING_SPIRIT, &[(CounterKind::Finality, 1)])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        return_it_with_finality,
        "Whenever Excava attacks, return up to one target artifact, creature, or non-Aura enchantment card with mana value 3 or less from your graveyard to the battlefield with a finality counter on it. It's a 1/1 Spirit creature with flying in addition to its other types.",
    )
    .targets(&[up_to_one(small_artifact_creature_or_non_aura_enchantment_card)])],
    ..oracle::EXCAVA_THE_RISEN_PAST
};
