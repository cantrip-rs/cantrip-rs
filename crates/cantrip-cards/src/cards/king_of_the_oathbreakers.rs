use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::Which};
use cantrip_oracle as oracle;

/// "King of the Oathbreakers or another Spirit you control" (CR 201.5, 109.5): King, whatever he is, or another permanent his
/// controller controls that is a Spirit, the word read through his text (CR 612).
fn king_or_your_spirit(q: &dyn Query, me: &Asker, permanent: ObjectId) -> bool {
    Which::ThisOrAnother.admits(me.source, permanent, || {
        q.controller(permanent) == me.controller && q.chars(permanent).has_subtype(q.words(me.source).subtype(Subtype::Spirit))
    })
}

/// "Whenever King of the Oathbreakers or another Spirit you control becomes the target of a spell" (CR 603.2e): each of several
/// one spell targets, once, whoever casts it. An ability that targets one triggers nothing.
fn targeted_by_a_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(id), ability: false, .. } if q.is_on_battlefield(*id) && king_or_your_spirit(q, me, *id) => {
            Fired::about(Target::Object(*id))
        }
        _ => None,
    }
}

/// "Whenever King of the Oathbreakers or another Spirit you control phases in" (CR 702.26c): each of several that phase in
/// together, those that phase in with King too.
fn phases_in(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::PhasedIn { permanent, .. } if king_or_your_spirit(q, me, *permanent) => Fired::about(Target::Object(*permanent)),
        _ => None,
    }
}

/// "It phases out" (CR 702.26b): the permanent that became the target, King or the other Spirit. The spell then finds that
/// target gone from the battlefield as it resolves (CR 702.26d, 608.2b).
fn it_phases_out(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(targeted) = item.subject.object() {
        g.phase_out(&[targeted]);
    }
    Ok(())
}

fn a_tapped_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::WHITE_FLYING_SPIRIT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::BECAME_TARGET, targeted_by_a_spell),
            it_phases_out,
            "Whenever King of the Oathbreakers or another Spirit you control becomes the target of a spell, it phases out.",
        ),
        triggered(
            when_asked(EventMask::PHASED_IN, phases_in),
            a_tapped_spirit,
            "Whenever King of the Oathbreakers or another Spirit you control phases in, create a tapped 1/1 white Spirit creature token with flying.",
        ),
    ],
    ..oracle::KING_OF_THE_OATHBREAKERS
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
