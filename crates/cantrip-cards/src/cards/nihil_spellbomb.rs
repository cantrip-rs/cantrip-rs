use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this artifact is put into a graveyard from the battlefield, you may pay {B}. If you do, draw a card." (CR 603.2, 603.6c,
/// 118.12): the controller is asked as the trigger resolves, and draws one card only if they paid.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_DIES,
            |g, item| effects::may_pay_to_draw(g, item, cost("{B}")),
            "When this artifact is put into a graveyard from the battlefield, you may pay {B}. If you do, draw a card.",
        ),
        ability(TAP.and(SACRIFICE_THIS), effects::exile_first_target_players_graveyard, "{T}, Sacrifice this artifact: Exile target player's graveyard.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::NIHIL_SPELLBOMB
};
