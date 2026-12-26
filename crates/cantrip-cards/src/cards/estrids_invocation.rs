use cantrip_api::*;
use cantrip_mechanics::{copy, effects, triggers};
use cantrip_oracle as oracle;

/// The ability the copy's exception adds (CR 707.9a). It exiles the enchantment and returns it at once, a new object that may copy
/// something else (CR 400.7).
pub static EXCEPTION: CardDef = CardDef {
    name: "Estrid's Invocation (copy exception)",
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, |g, item| effects::may_exile_then_return(g, item, item.object), "At the beginning of your upkeep, you may exile this enchantment. If you do, return it to the battlefield under its owner's control."),
    ],
    ..CardDef::BLANK
};

/// "You may have this enchantment enter as a copy of an enchantment you control, except it has [the exception's ability]" (CR 614.1c, 707.2,
/// 707.9a): a choice, not a target (CR 608.2d). Declined, it enters as itself, with no abilities (the ruling).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    copy::enter_as_copy_of_one_you_control(g, entry, |c| c.is(CardType::Enchantment), |q, copy| copy.with_ability(AbilityRef { card: q.card_id(&EXCEPTION), index: 0 }), CopyAlso::NONE)
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::ESTRIDS_INVOCATION };

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
