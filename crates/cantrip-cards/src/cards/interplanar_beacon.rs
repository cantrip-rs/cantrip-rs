use cantrip_api::*;
use cantrip_mechanics::{effects, mana, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a planeswalker spell, you gain 1 life." (CR 603.2) and "{1}, {T}: Add two mana of different colors. Spend
/// this mana only to cast planeswalker spells." (CR 605.1a, 106.6): each of the two may go to a different spell (the ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_planeswalker_spell),
            effects::gain_one_life,
            "Whenever you cast a planeswalker spell, you gain 1 life.",
        ),
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(
            cost("{1}, {T}"),
            add_one_bundle_of(mana::TWO_DIFFERENT_COLORS, 0).only_for(ManaRestriction::PLANESWALKER_SPELLS),
            "{1}, {T}: Add two mana of different colors. Spend this mana only to cast planeswalker spells.",
        ),
    ],
    labels: mana::TWO_DIFFERENT_COLORS_LABELS,
    ..oracle::INTERPLANAR_BEACON
};
