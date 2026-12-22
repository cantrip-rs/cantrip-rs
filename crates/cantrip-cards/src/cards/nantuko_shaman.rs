use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// The intervening "if you control no tapped lands" (CR 603.4): checked as this creature enters and again as the ability resolves.
fn you_control_no_tapped_lands(q: &dyn Query, asker: &Asker) -> bool {
    !q.permanents_of(asker.controller).into_iter().any(|id| q.obj(id).tapped && q.chars(id).is(CardType::Land))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this creature enters, if you control no tapped lands, draw a card.").condition(you_control_no_tapped_lands),
        suspend::ability(mana("{2}{G}{G}"), "Suspend 1\u{2014}{2}{G}{G}"),
    ],
    suspend: Some(SuspendDef { count: 1, cost: mana("{2}{G}{G}") }),
    ..oracle::NANTUKO_SHAMAN
};
