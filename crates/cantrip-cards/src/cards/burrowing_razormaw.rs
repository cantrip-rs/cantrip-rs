use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// "When this creature dies, mill four cards." (CR 603.2, 700.4, 701.17a): the controller of the creature mills four cards from
/// their own library when it goes to a graveyard from the battlefield.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, effects::you_mill::<4>, "When this creature dies, mill four cards.")],
    ..oracle::BURROWING_RAZORMAW
};
