//! "Modified" (CR 700.9): a permanent with a counter on it, that is equipped, or that is enchanted by an Aura its controller controls.

use cantrip_api::*;

use crate::targets;

/// Whether `id` is a modified permanent (CR 700.9), through the layers: it has one or more counters of any kind on it, an Equipment
/// is attached to it (whoever controls the Equipment), or an Aura controlled by the permanent's controller is attached to it (an
/// Aura an opponent controls does not make it modified). Costume Closet and Silver Sable, Mercenary Leader ask it.
///
/// Asked by a look-back ability ("whenever a modified creature leaves the battlefield", CR 603.10a), `q` is the game as it was just
/// before the event (the core's `BoardThen`): the permanent's counters are its last-known ones, and what was attached to it then is
/// what `permanents_of` and `attached_to` say then - an Equipment or Aura that left with it (a "destroy all nonland permanents")
/// included, one that left earlier not.
pub fn is_modified(q: &dyn Query, id: ObjectId) -> bool {
    q.is_modified(id)
}

/// `is_modified` for a layer-6 static ability's condition ("has flying as long as it's modified", CR 604.1, 613.1f), where
/// the Equipment and Auras are judged on what the layers before the one being applied made them and the controller is as the
/// layers stand (`LayerQuery::chars`, `LayerQuery::controller`). `itself_while_modified` asks it.
pub fn is_modified_in_layers(view: &dyn LayerQuery, id: ObjectId) -> bool {
    let state = view.state();
    state.obj(id).has_counters()
        || state
            .battlefield()
            .iter()
            .any(|&a| state.obj(a).attached_to == Some(id) && modifies(&view.chars(a), view.controller(a), view.controller(id)))
}

/// "This creature ... as long as it's modified" (CR 700.9, 604.1, 613.1f): the source while a counter, an Equipment or an Aura its
/// controller controls is on it, asked again on every pass, so it has the ability from the moment it is modified and loses it with
/// the last modification. Obstinate Gargoyle, Orochi Merge-Keeper and Skyward Spider print it.
pub fn itself_while_modified(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && is_modified_in_layers(q, source)
}

fn modified_creature_filter(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::on_battlefield(q, id) && q.chars(id).is(CardType::Creature) && is_or_was_modified(q, id))
}

fn modified_creature_you_control_filter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    modified_creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) == asker.controller)
}

/// "Modified creature" (CR 700.9), whoever controls it, as "Enchant modified creature" (CR 702.5a, 303.4c) asks while the Aura is
/// attached too: the Aura itself is then one of the Auras that may keep the creature modified. Lion Umbra prints it.
pub const MODIFIED_CREATURE: TargetSpec = target(modified_creature_filter);

/// "Target modified creature you control" (CR 115.1, 700.9). Silver Sable, Mercenary Leader prints it.
pub const MODIFIED_CREATURE_YOU_CONTROL: TargetSpec = target(modified_creature_you_control_filter);

/// Whether `id` is modified, or was as it last was on the battlefield if it has left or phased out since (CR 700.9, 608.2h): "if it's
/// modified", asked again of the source of an ability as that ability resolves (CR 603.4, 113.7a). An ability that looks back as
/// the permanent leaves asks `is_modified`, of the game just before the event. Ian the Reckless prints it.
pub fn is_or_was_modified(q: &dyn Query, id: ObjectId) -> bool {
    let s = q.state();
    match s.last_known(id).or_else(|| s.phased_last_known(id)) {
        Some(last) => last.modified,
        None => is_modified(q, id),
    }
}
