use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, effects::may_cast_first_target_free_exiling_it, "Whenever this creature attacks, you may cast target instant or sorcery card with mana value less than or equal to this creature's power from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead.")
        .targets(&[target(targets::instant_or_sorcery_card_in_your_graveyard_up_to_source_power)])],
    ..oracle::DREADHORDE_ARCANIST
};
