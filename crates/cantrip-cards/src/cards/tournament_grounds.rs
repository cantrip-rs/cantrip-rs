use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        // "Spend this mana only to cast a Knight or Equipment spell" (CR 106.6, 205.3): spells only, a spell with either subtype.
        mana_ability(
            TAP,
            add_one_of(&[Color::Red, Color::White, Color::Black])
                .only_for(ManaRestriction::Subtypes(SubtypeSpells::of_any(&[Subtype::Knight, Subtype::Equipment]))),
            "{T}: Add {R}, {W}, or {B}. Spend this mana only to cast a Knight or Equipment spell.",
        ),
    ],
    ..oracle::TOURNAMENT_GROUNDS
};
