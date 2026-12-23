use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{B}").and(EXILE_THIS), tokens::incubate_n::<2>, "{B}, Exile this card from your graveyard: Incubate 2. Activate only as a sorcery.")
            .from(ZoneKind::Graveyard)
            .sorcery_speed(),
    ],
    ..oracle::ICHOR_DRINKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
