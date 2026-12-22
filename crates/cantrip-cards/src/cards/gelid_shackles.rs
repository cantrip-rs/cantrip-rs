use cantrip_api::*;
use cantrip_mechanics::{attach, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature gains defender until end of turn" (CR 702.3a, 303.4).
fn enchanted_creature_gains_defender(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    attach::enchanted_creature_gains_until_end_of_turn(g, item, Keyword::Defender);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    // "Enchanted creature can't block, and its activated abilities can't be activated" (CR 509.1b, 602.5).
    block_rules: &[attach::enchanted_creature_cant_block],
    activation_rules: &[attach::enchanted_permanent_cant_activate],
    abilities: &[ability(cost("{S}"), enchanted_creature_gains_defender, "{S}: Enchanted creature gains defender until end of turn.")],
    ..oracle::GELID_SHACKLES
};
