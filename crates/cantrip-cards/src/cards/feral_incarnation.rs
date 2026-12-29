use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create three 3/3 green Beast creature tokens." (CR 111.1): three `BEAST_3_3` under the spell's controller. Convoke is the
/// content JSON's `"convoke": true`. Only this card makes three at once; Thragtusk and Elder Gargaroth make one.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| tokens::create(g, item.controller, &tokens::BEAST_3_3, 3).map(drop)),
    ..oracle::FERAL_INCARNATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_3_3];
