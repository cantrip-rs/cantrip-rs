use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "If this card is in your opening hand, you may begin the game with it on the battlefield" (CR 103.6a) is the Leylines' shared
/// opening-hand action. "You may cast spells as though they had flash" (CR 702.8a, 113.6): a static ability, so only
/// while this is on the battlefield, for every spell its controller casts, of whatever type and from whatever zone
/// (`statics::spells_you_cast`); an opponent's spells are not "spells you cast", and a land is never cast (CR 305.1).
pub static CARD: CardDef = CardDef {
    flash_rules: &[statics::spells_you_cast],
    opening_hand: Some(statics::BEGIN_ON_THE_BATTLEFIELD),
    ..oracle::LEYLINE_OF_ANTICIPATION
};
