use cantrip_api::*;
use cantrip_mechanics::{copy, delayed};
use cantrip_oracle as oracle;

/// The ability the copy's exception adds (CR 707.9a): it sets up the return, which happens at the beginning of the next end step whatever
/// this creature is by then, and not if it has left the battlefield (CR 603.7c).
pub static EXCEPTION: CardDef = CardDef {
    name: "Sakashima the Impostor (copy exception)",
    abilities: &[ability(
        cost("{2}{U}{U}"),
        |g, item| {
            delayed::at_next_end_step(g, item, 0, Target::Object(item.object));
            Ok(())
        },
        "{2}{U}{U}: Return Sakashima the Impostor to its owner's hand at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::return_subject_to_hand, "Return Sakashima the Impostor to its owner's hand at the beginning of the next end step.")],
    ..CardDef::BLANK
};

/// "You may have Sakashima the Impostor enter as a copy of any creature on the battlefield, except its name is Sakashima the Impostor, it's
/// legendary in addition to its other types, and it has [the exception's ability]" (CR 614.1c, 707.2, 707.9a-b): a choice, not a target (CR
/// 608.2d). Declined, it is a 3/1 with no abilities (the ruling).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    copy::enter_as_copy(g, entry, |c| c.is(CardType::Creature), |q, copy| {
        copy.named("Sakashima the Impostor").legendary().with_ability(AbilityRef { card: q.card_id(&EXCEPTION), index: 0 })
    })
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::SAKASHIMA_THE_IMPOSTOR };

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
