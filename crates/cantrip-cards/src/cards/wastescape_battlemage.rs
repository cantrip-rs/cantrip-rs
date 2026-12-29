use cantrip_api::*;
use cantrip_mechanics::{effects, kicker as kicked, targets};
use cantrip_oracle as oracle;

/// "When you cast this spell, if it was kicked with its {G} kicker" (CR 603.4, 702.33f).
fn cast_with_the_first_kicker(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if *spell == source && kicked::spell_kicked_with_first(q, source) => Fired::PLAIN,
        _ => None,
    }
}

/// "When you cast this spell, if it was kicked with its {1}{U} kicker" (CR 603.4, 702.33f).
fn cast_with_the_second_kicker(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if *spell == source && kicked::spell_kicked_with_second(q, source) => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{G}")),
    optional_cost: Some(kicked::and_or(cost("{1}{U}"))),
    labels: &["Cast without its {1}{U} kicker", "Kicker {1}{U}: return an opponent's creature"],
    abilities: &[
        triggered(
            when_this_spell_is_cast(cast_with_the_first_kicker),
            effects::exile_first_target,
            "When you cast this spell, if it was kicked with its {G} kicker, exile target artifact or enchantment an opponent controls.",
        )
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT_AN_OPPONENT_CONTROLS]),
        triggered(
            when_this_spell_is_cast(cast_with_the_second_kicker),
            effects::return_first_target_to_hand,
            "When you cast this spell, if it was kicked with its {1}{U} kicker, return target creature an opponent controls to its owner's hand.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::WASTESCAPE_BATTLEMAGE
};
