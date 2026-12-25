use cantrip_api::*;
use cantrip_mechanics::{hand, select};
use cantrip_oracle as oracle;

const ONE_OF_THE_FOUR_TYPES: select::Selection =
    select::artifact_creature_enchantment_or_land_cards(select::up_to(1));

/// "Each player may put an artifact, creature, enchantment, or land card from their hand onto the battlefield" (CR 101.4): all the
/// chosen cards enter at once, each under its chooser's control.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    hand::each_may_put_onto_battlefield(g, &players, item.object, ONE_OF_THE_FOUR_TYPES)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::SHOW_AND_TELL };
