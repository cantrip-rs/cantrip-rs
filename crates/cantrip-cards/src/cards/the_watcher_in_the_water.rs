use cantrip_api::*;
use cantrip_mechanics::{lands, mana, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you draw a card during an opponent's turn" (CR 121.2, 603.2): the turn is part of the event, so a draw on your own
/// turn never triggers it.
fn you_draw_during_an_opponents_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if q.state().turn.active == me.controller {
        return None;
    }
    triggers::you_draw_a_card(q, me, event)
}

fn create_a_tentacle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BLUE_TENTACLE, 1)?;
    Ok(())
}

/// "Untap up to one target Kraken and put a stun counter on up to one target nonland permanent" (CR 608.2b, 122.1d): in that
/// order, each part for its own target while legal. A stun counter on the Kraken is removed instead of it untapping (the ruling).
fn untap_and_stun(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(kraken) = targets::object(g, item, 0) {
        g.untap(kraken);
    }
    if let Some(permanent) = targets::object(g, item, 1) {
        g.add_counters(permanent, CounterKind::Stun, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped_with_counters::<{ CounterKind::Stun as usize }, 9>),
    abilities: &[
        triggered(
            when_asked(EventMask::DREW, you_draw_during_an_opponents_turn),
            create_a_tentacle,
            "Whenever you draw a card during an opponent's turn, create a 1/1 blue Tentacle creature token.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_dies::<{ lands::sub(Subtype::Tentacle) }>),
            untap_and_stun,
            "Whenever a Tentacle you control dies, untap up to one target Kraken and put a stun counter on up to one target nonland permanent.",
        )
        .targets(&[
            up_to_one(targets::permanent_of_subtype::<{ lands::sub(Subtype::Kraken) }>),
            targets::NONLAND_PERMANENT.optional(),
        ]),
    ],
    ..oracle::THE_WATCHER_IN_THE_WATER
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLUE_TENTACLE];
