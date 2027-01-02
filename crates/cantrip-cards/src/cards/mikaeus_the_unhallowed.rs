use cantrip_api::*;
use cantrip_mechanics::{prevention, statics, undying};
use cantrip_oracle as oracle;

/// "Whenever a Human deals damage to you" (CR 603.2, 120.2): one trigger for each Human that deals damage, combat or not, to
/// the ability's controller, the Human its subject (zero damage is no event, CR 120.8). A Human is a permanent, or was one as it last
/// existed (CR 109.2, 608.2h), not a Human card discarded for its ability or a spell. "Human" is read through the words of this card's text (CR 205.3m, 612.2).
fn human_deals_damage_to_you(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(p), .. }
            if *p == asker.controller
                && prevention::is_a_permanent_as_a_source(q, *source)
                && q.chars(*source).has_subtype(q.words(asker.source).subtype(Subtype::Human)) =>
        {
            Fired::about(Target::Object(*source))
        }
        _ => None,
    }
}

/// "Destroy it" (CR 701.8a): the Human that dealt the damage, if it is still the same object on the battlefield (CR 400.7).
fn destroy_the_human(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.destroy_all(&item.subject.object().into_iter().collect::<Vec<_>>());
    Ok(())
}

/// "Other non-Human creatures you control" (CR 613.1f, 613.4c): the creatures its controller controls but this one, that are not Humans as
/// the earlier layers made them, "Human" read through the words of this card's text (CR 205.3m, 612.2).
fn other_non_human_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::other_creatures_you_control(q, source, affected, so_far) && !so_far.has_subtype(q.words(source).subtype(Subtype::Human))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, human_deals_damage_to_you),
        destroy_the_human,
        "Whenever a Human deals damage to you, destroy it.",
    )],
    statics: &[
        static_ability(
            Layer::PtModify,
            other_non_human_creatures_you_control,
            statics::plus_pt::<1, 1>,
            "Other non-Human creatures you control get +1/+1.",
        ),
        static_ability(
            Layer::Ability,
            other_non_human_creatures_you_control,
            statics::grant_delayed_ability,
            "Other non-Human creatures you control have undying.",
        ),
    ],
    delayed: &[undying::trigger(
        "Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)",
    )],
    ..oracle::MIKAEUS_THE_UNHALLOWED
};
