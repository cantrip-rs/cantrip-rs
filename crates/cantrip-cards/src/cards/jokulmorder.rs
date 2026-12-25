use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you play an Island" (`triggers::land_played_by`, CR 305.1): the land played by the ability's controller has the
/// Island subtype, read through the card's own words (CR 612.2) as Mold Demon reads Swamp.
fn you_play_an_island(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let land = triggers::land_played_by(me.controller, event)?;
    if q.chars(land).has_subtype(q.words(me.source).subtype(Subtype::Island)) { Fired::PLAIN } else { None }
}

/// "When this creature enters, sacrifice it unless you sacrifice five lands." (CR 608.2c, 701.21a, 118.12): a payer who can't
/// sacrifice five lands is not asked (CR 118.3), and the creature is sacrificed.
fn sacrifice_unless_sacrifice_five_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.may_pay(g.item_asker(item, item.controller), item.object, sacrifice(5, targets::filters::land), &PAY_QUESTION)? {
        g.sacrifice(item.controller, &[item.object]);
    }
    Ok(())
}

static PAY_QUESTION: Question = Question::new(
    "Pay",
    "sacrifice five lands, or sacrifice {subject}?",
    "",
    "Sacrifice five lands",
    "Sacrifice {subject}",
)
.no_default();

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    // Trample; "This creature doesn't untap during your untap step." (CR 502.3)
    keywords: Keywords::of(&[Keyword::Trample, Keyword::DoesNotUntap]),
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            sacrifice_unless_sacrifice_five_lands,
            "When this creature enters, sacrifice it unless you sacrifice five lands.",
        ),
        triggered(
            when_asked(EventMask::LAND_PLAYED, you_play_an_island),
            effects::may_untap_this_if_tapped,
            "Whenever you play an Island, you may untap this creature.",
        ),
    ],
    ..oracle::JOKULMORDER
};
