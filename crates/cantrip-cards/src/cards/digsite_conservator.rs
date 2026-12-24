use cantrip_api::*;
use cantrip_mechanics::{discover, effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY_TO_DISCOVER: Question = Question::new("Pay", "pay {cost} to discover 4?", "", "Pay {cost}", "Decline");

/// "When this creature dies, you may pay {4}. If you do, discover 4." (CR 608.2d, 118.12, 701.57a)
fn may_pay_to_discover_4(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{4}"), &PAY_TO_DISCOVER)? {
        discover::discover(g, item.controller, 4)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(SACRIFICE_THIS, effects::exile_targets, "Sacrifice this creature: Exile up to four target cards from a single graveyard. Activate only as a sorcery.")
            .targets(&[targets::CARD_IN_A_GRAVEYARD.between(0, 4).together(targets::IN_A_SINGLE_GRAVEYARD)])
            .sorcery_speed(),
        triggered(triggers::THIS_DIES, may_pay_to_discover_4, "When this creature dies, you may pay {4}. If you do, discover 4."),
    ],
    ..oracle::DIGSITE_CONSERVATOR
};
