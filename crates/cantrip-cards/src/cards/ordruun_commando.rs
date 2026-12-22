use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}"), prevention::next_1_damage_to_this_this_turn,
            "{W}: Prevent the next 1 damage that would be dealt to this creature this turn."),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 1 damage that would be dealt to this creature this turn.")],
    ..oracle::ORDRUUN_COMMANDO
};
