use cantrip_api::*;
use cantrip_mechanics::statics::subtype_spell;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a Merfolk spell, you may pay {1}. If you do, create a 1/1 blue Merfolk creature token." (CR 603.2, 118.12,
/// 608.2c, 111.1): the payment is offered when the trigger resolves, to the Emperor's controller; the token is made only if it is
/// paid. The card's own ability asks the question and makes the token in one resolution (CR 608.2c: "if you do" follows the payment).
static PAY_FOR_A_TOKEN: Question = Question::new("Pay", "pay {cost} to create a 1/1 blue Merfolk creature token?", "", "Pay {cost}", "Decline");

fn pay_one_for_a_merfolk_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY_FOR_A_TOKEN)? {
        tokens::create(g, item.controller, &tokens::MERFOLK, 1)?;
    }
    Ok(())
}

/// "You may look at the top card of your library any time. You may cast Merfolk spells from the top of your library" (CR 401.5,
/// 601.3): the play rules `LookAtLibraryTop` and `LibraryTopSpells` with a Merfolk spell filter (CR 205.3m, so a kindred spell counts).
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::LibraryTopSpells(subtype_spell::<{ lands::sub(Subtype::Merfolk) }>, None)],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::subtype_spell_you_cast::<{ lands::sub(Subtype::Merfolk) }>),
        pay_one_for_a_merfolk_token,
        "Whenever you cast a Merfolk spell, you may pay {1}. If you do, create a 1/1 blue Merfolk creature token.",
    )],
    ..oracle::EMPEROR_MIHAIL_II
};

pub static EXTRA: &[&CardDef] = &[&tokens::MERFOLK];
