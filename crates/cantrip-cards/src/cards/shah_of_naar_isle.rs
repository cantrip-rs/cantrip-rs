use cantrip_api::*;
use cantrip_mechanics::{echo, players};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(
            cost("{0}"),
            "Echo {0} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"
        ),
        triggered(
            echo::THIS_ECHO_COST_IS_PAID,
            players::each_other_player_may_draw_up_to::<3>,
            "When this creature's echo cost is paid, each opponent may draw up to three cards.",
        ),
    ],
    ..oracle::SHAH_OF_NAAR_ISLE
};
