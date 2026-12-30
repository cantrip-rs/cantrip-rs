use cantrip_api::*;
use cantrip_mechanics::{effects, library, select};
use cantrip_oracle as oracle;

/// "You may mill three cards. Then return a creature card from your graveyard to the battlefield." (CR 701.17a, 608.2c, 608.2d):
/// the mill is optional (`effects::may_mill`), and the return happens whether or not you milled. The creature card is chosen as
/// the spell resolves, from your graveyard alone (CR 608.2d), and one is returned whenever there is one. It enters under your
/// control.
fn may_mill_three_then_return_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_mill(g, item, 3)?;
    g.end_sentence();
    library::return_a_card_from_your_graveyard_to_the_battlefield(g, item, select::creature_cards(select::as_many_as_can(1)))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], may_mill_three_then_return_a_creature),
    ..oracle::SUMMON_UNDEAD
};
