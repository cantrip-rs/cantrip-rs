use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::combat;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    block_rules: &[combat::attached_creature_cant_be_blocked_except_by_walls],
    ..oracle::PROWLERS_HELM
};
