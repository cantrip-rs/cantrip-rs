use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP.and(sacrifice(1, targets::filters::artifact)), effects::target_player_mills::<3>, "{T}, Sacrifice an artifact: Target player mills three cards.")
            .targets(&[targets::PLAYER]),
        triggered(triggers::ARTIFACT_ENTERS, effects::may_untap_self, "Whenever an artifact enters, you may untap this artifact."),
    ],
    ..oracle::GRINDING_STATION
};
