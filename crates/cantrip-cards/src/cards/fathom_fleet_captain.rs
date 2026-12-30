use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "If you control another nontoken Pirate" (CR 603.4), the word Pirate read through this card's text (CR 612.2).
fn you_control_another_nontoken_pirate(q: &dyn Query, asker: &Asker) -> bool {
    let pirate = q.words(asker.source).subtype(Subtype::Pirate);
    q.permanents_of(asker.controller).into_iter().any(|id| id != asker.source && !q.obj(id).token && q.chars(id).has_subtype(pirate))
}

const PAY: Question = Question::new("Pay", "pay {cost} to create a 2/2 black Pirate creature token with menace?", "", "Pay {cost}", "Don't pay");

/// "You may pay {2}. If you do, create a 2/2 black Pirate creature token with menace." (CR 118.12).
fn pay_for_a_pirate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}"), &PAY)? {
        tokens::create(g, item.controller, &tokens::PIRATE_2_2_BLACK_MENACE, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        pay_for_a_pirate,
        "Whenever this creature attacks, if you control another nontoken Pirate, you may pay {2}. If you do, create a 2/2 black Pirate creature token with menace.",
    )
    .condition(you_control_another_nontoken_pirate)],
    ..oracle::FATHOM_FLEET_CAPTAIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::PIRATE_2_2_BLACK_MENACE];
