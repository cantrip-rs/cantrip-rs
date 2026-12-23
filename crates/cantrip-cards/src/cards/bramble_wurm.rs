use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::gain_life_amount::<5>, "When this creature enters, you gain 5 life."),
        ability(
            cost("{2}{G}").and(EXILE_THIS),
            effects::gain_life_amount::<5>,
            "{2}{G}, Exile this card from your graveyard: You gain 5 life.",
        )
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::BRAMBLE_WURM
};
