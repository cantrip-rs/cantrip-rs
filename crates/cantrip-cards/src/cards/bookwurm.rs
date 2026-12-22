use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::gain_life_then_draw::<3, 1>, "When this creature enters, you gain 3 life and draw a card."),
        ability(cost("{2}{G}"), effects::put_this_into_library_below::<2>, "{2}{G}: Put this card from your graveyard into your library third from the top.")
            .from(ZoneKind::Graveyard),
    ],
    ..oracle::BOOKWURM
};
