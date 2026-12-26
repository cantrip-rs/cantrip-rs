use cantrip_api::*;
use cantrip_mechanics::{copy, dethrone};
use cantrip_oracle as oracle;

/// Dethrone, as the copy's exception adds it (CR 707.9a, 702.105a).
pub static EXCEPTION: CardDef = CardDef {
    name: "Dack's Duplicate (copy exception)",
    abilities: &[dethrone::TRIGGER],
    ..CardDef::BLANK
};

/// "You may have this creature enter as a copy of any creature on the battlefield, except it has haste and dethrone" (CR 614.1c, 707.2,
/// 707.9a): a choice, not a target (CR 608.2d). Both are part of its copiable values, so a later copy of it has them too.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    copy::enter_as_copy(g, entry, |c| c.is(CardType::Creature), |q, copy| {
        copy.with_keyword(Keyword::Haste).with_ability(AbilityRef { card: q.card_id(&EXCEPTION), index: 0 })
    })
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::DACKS_DUPLICATE };

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
