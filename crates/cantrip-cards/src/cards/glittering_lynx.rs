use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    preventions: &[prevention::ALL_DAMAGE_TO_THIS],
    abilities: &[ability(
        cost("{2}"),
        prevention::this_loses_its_first_prevention_until_end_of_turn,
        "{2}: Until end of turn, this creature loses \"Prevent all damage that would be dealt to this creature.\" Any player may activate this ability.",
    )
    .any_player_may_activate()],
    ..oracle::GLITTERING_LYNX
};
