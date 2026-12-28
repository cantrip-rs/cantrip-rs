use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Each other creature you control that's a Wolf or a Werewolf" (CR 613.4c) as a static ability's `StaticDef::affects`: one bonus
/// for a creature that is both (the ruling). Both types are words of this card's text (CR 612.2).
fn other_wolves_and_werewolves_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let words = q.words(source);
    statics::other_creatures_you_control(q, source, affected, so_far)
        && (so_far.has_subtype(words.subtype(Subtype::Wolf)) || so_far.has_subtype(words.subtype(Subtype::Werewolf)))
}

/// "Non-Human Werewolves you control can't transform" (CR 101.2, 701.27) as a `CardDef::transform_bans` entry: a Werewolf that is no
/// Human (the ruling), as it is now, so a Human Werewolf still turns into the Werewolf it then stays.
fn non_human_werewolves_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let words = q.words(asker.source);
    let chars = q.chars(id);
    q.controller(id) == asker.controller
        && chars.has_subtype(words.subtype(Subtype::Werewolf))
        && !chars.has_subtype(words.subtype(Subtype::Human))
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_wolves_and_werewolves_you_control,
        statics::plus_pt::<1, 1>,
        "Each other creature you control that's a Wolf or a Werewolf gets +1/+1.",
    )],
    transform_bans: &[non_human_werewolves_you_control],
    ..oracle::IMMERWOLF
};
