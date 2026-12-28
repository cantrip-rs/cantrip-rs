use cantrip_api::*;
use cantrip_mechanics::{effects, land_cards_in_graveyard, triggers};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each land card in your graveyard" (CR 601.2f, 118.7a): counted as the cost is
/// determined; only generic mana is reduced, and the mana value stays 11.
fn for_each_land_card_in_your_graveyard(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(land_cards_in_graveyard(q, player) as u32)
}

/// "Other creatures you control get +3/+3 and gain trample until end of turn" (CR 611.2c): the creatures controlled as it
/// resolves.
fn pump_the_others(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_other_creatures_you_control_and_gain(g, item, 3, 3, &[Keyword::Trample]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[for_each_land_card_in_your_graveyard],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        pump_the_others,
        "When this creature enters, other creatures you control get +3/+3 and gain trample until end of turn.",
    )],
    ..oracle::RUMBLEWEED
};
