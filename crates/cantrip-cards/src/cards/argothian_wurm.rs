use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::any_player_may_sacrifice_a_land_to_put_this_on_top_of_library,
        "When this creature enters, any player may sacrifice a land of their choice. If a player does, put this creature on top of its owner's library.",
    )],
    ..oracle::ARGOTHIAN_WURM
};
