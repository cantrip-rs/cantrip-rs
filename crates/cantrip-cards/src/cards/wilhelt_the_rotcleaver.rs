use cantrip_api::*;
use cantrip_mechanics::{effects, select, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever another Zombie you control dies, if it didn't have decayed" (CR 603.4, 603.10a, 702.147): a Zombie other than this one,
/// as it last was, whose keywords then did not include decayed. Its last-known information can't change, so the "if" holds or not
/// from the moment it triggers.
fn another_zombie_without_decayed_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::Another, event, |q, old| {
        let chars = q.chars(old);
        chars.has_subtype(q.words(me.source).subtype(Subtype::Zombie)) && !chars.has(Keyword::Decayed)
    })?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

const A_ZOMBIE: select::Selection = select::Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Zombie)]).called("Zombie");

/// "You may sacrifice a Zombie. If you do, draw a card." (CR 608.2c-d, 701.21a): chosen as it resolves; only a sacrifice draws.
fn may_sacrifice_a_zombie_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, A_ZOMBIE)?.is_empty() {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_zombie_without_decayed_dies),
            tokens::create_a_decayed_zombie,
            "Whenever another Zombie you control dies, if it didn't have decayed, create a 2/2 black Zombie creature token with decayed.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            may_sacrifice_a_zombie_to_draw,
            "At the beginning of your end step, you may sacrifice a Zombie. If you do, draw a card.",
        ),
    ],
    ..oracle::WILHELT_THE_ROTCLEAVER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_DECAYED];
