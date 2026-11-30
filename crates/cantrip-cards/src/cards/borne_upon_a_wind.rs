use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You may cast spells this turn as though they had flash. Draw a card." The permission is a rule about its controller for
/// the rest of the turn (`effects::cast_spells_as_though_flash_this_turn`, CR 702.8a, 514.2).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::cast_spells_as_though_flash_this_turn(g, item)?;
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::BORNE_UPON_A_WIND };
