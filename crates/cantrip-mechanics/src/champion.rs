//! Champion an [object] (CR 702.72a), a keyword that represents two linked triggered abilities (CR 607.2k) -
//!
//! - "When this permanent enters, sacrifice it unless you exile another [object] you control" (`A_CREATURE`, `AN_ELEMENTAL` and
//!   the like, one for each quality printed), and
//! - "When this permanent leaves the battlefield, return the exiled card to the battlefield under its owner's control"
//!   (`WHEN_THIS_LEAVES`).
//!
//! A card with champion lists both abilities among its `abilities`, the first one being the constant for the quality it prints.
//!
//! What is exiled is chosen as the first ability resolves and is not a target. It is exiled for good, linked with the ability's
//! source (CR 607.2a), and not "until" that leaves (CR 610.3): a champion that left before the ability resolved still lets its
//! controller exile something, and nothing returns it. A quality that is a type is any permanent with that type - a kindred
//! enchantment is a Faerie - read through the words of the champion's text (CR 612.2).
//!
//! "A permanent is 'championed' by another permanent if the latter exiles the former as the direct result of a champion
//! ability" (CR 702.72c): `a_subtype_is_championed_with_this` reads that from the exile and what caused it, so it needs no event of
//! its own.

use crate::lands::{sub, word};
use crate::select::{Selection, exactly};
use cantrip_api::*;

/// "Sacrifice it unless you exile another [quality] you control" (CR 702.72a, 118.12a): with no other such permanent that can be
/// exiled (`Game::can_exile`) there is nothing to ask. Otherwise the ability's controller says whether they exile one and then which, even when the champion is no
/// longer there to be sacrificed.
fn exile_another_or_sacrifice_this(g: &mut dyn Game, item: &StackItem, quality: ObjectFilter, other: &'static str, question: &'static Question) -> Result<(), Suspend> {
    let (this, you) = (item.object, item.controller);
    let asker = g.item_asker(item, you);
    let candidates: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| id != this && quality(&*g, &asker, id) && g.can_exile(id)).collect();
    if candidates.is_empty() || !crate::effects::ask_may(g, you, this, Purpose::Ask(question))? {
        g.sacrifice(you, &[this]);
        return Ok(());
    }
    let chosen = crate::choose::select(g, you, this, Purpose::Exile, candidates, Selection::new(exactly(1)).called(other))?;
    g.exile_with(&chosen, g.linked(item), false);
    Ok(())
}

fn creature(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature)
}

/// A permanent with either subtype, each read through the asking text's words (CR 612.2); one subtype is given twice.
fn either<const A: u16, const B: u16>(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.has_subtype(word(q, asker.source, A)) || chars.has_subtype(word(q, asker.source, B))
}

/// The first ability for one quality, in its article and its words.
macro_rules! champion {
    ($article:literal, $quality:literal, $filter:expr) => {{
        const ASK: Question = Question::new(
            "Champion",
            concat!("exile another ", $quality, " you control, or sacrifice {subject}?"),
            "",
            concat!("Exile another ", $quality),
            "Sacrifice {subject}",
        )
        .no_default();
        fn resolve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
            exile_another_or_sacrifice_this(g, item, $filter, concat!("other ", $quality), &ASK)
        }
        triggered(
            crate::triggers::THIS_ENTERS,
            resolve,
            concat!("Champion ", $article, " ", $quality, " — When this permanent enters, sacrifice it unless you exile another ", $quality, " you control."),
        )
    }};
}

/// "Champion a creature": Changeling Berserker, Changeling Hero and Changeling Titan.
pub const A_CREATURE: AbilityDef = champion!("a", "creature", creature);

/// "Champion an Elemental": Nova Chaser and Supreme Exemplar.
pub const AN_ELEMENTAL: AbilityDef = champion!("an", "Elemental", either::<{ sub(Subtype::Elemental) }, { sub(Subtype::Elemental) }>);

/// "Champion a Faerie": Mistbind Clique.
pub const A_FAERIE: AbilityDef = champion!("a", "Faerie", either::<{ sub(Subtype::Faerie) }, { sub(Subtype::Faerie) }>);

/// "Champion a Merfolk": Wanderwine Prophets.
pub const A_MERFOLK: AbilityDef = champion!("a", "Merfolk", either::<{ sub(Subtype::Merfolk) }, { sub(Subtype::Merfolk) }>);

/// "Champion a Goblin": Boggart Mob.
pub const A_GOBLIN: AbilityDef = champion!("a", "Goblin", either::<{ sub(Subtype::Goblin) }, { sub(Subtype::Goblin) }>);

/// "Champion a Kithkin": Thoughtweft Trio.
pub const A_KITHKIN: AbilityDef = champion!("a", "Kithkin", either::<{ sub(Subtype::Kithkin) }, { sub(Subtype::Kithkin) }>);

/// "Champion an Elf": Wren's Run Packmaster.
pub const AN_ELF: AbilityDef = champion!("an", "Elf", either::<{ sub(Subtype::Elf) }, { sub(Subtype::Elf) }>);

/// "Champion a Goblin or Shaman": Lightning Crafter.
pub const A_GOBLIN_OR_SHAMAN: AbilityDef = champion!("a", "Goblin or Shaman", either::<{ sub(Subtype::Goblin) }, { sub(Subtype::Shaman) }>);

/// "Champion a Treefolk or Warrior": Unstoppable Ash.
pub const A_TREEFOLK_OR_WARRIOR: AbilityDef = champion!("a", "Treefolk or Warrior", either::<{ sub(Subtype::Treefolk) }, { sub(Subtype::Warrior) }>);

/// Champion's second ability (CR 702.72a), the same for every quality: every card the first exiled returns, each under its
/// owner's control (CR 607.3), as a new object (CR 400.7). A token exiled has ceased to exist (CR 111.7).
pub const WHEN_THIS_LEAVES: AbilityDef = triggered(
    crate::triggers::THIS_LEAVES,
    crate::effects::return_exiled_to_battlefield,
    "Champion — When this permanent leaves the battlefield, return the exiled card to the battlefield under its owner's control.",
);

/// Whether what is resolving now is a champion ability of `permanent`: the first ability above, known by its text, printed on
/// the permanent or given to it.
fn champion_ability_resolving(q: &dyn Query, permanent: ObjectId) -> bool {
    resolving_item(q.state()).is_some_and(|item| {
        item.kind == StackKind::Triggered
            && item.object == permanent
            && q.card(item.ability.card).abilities.get(usize::from(item.ability.index)).is_some_and(|ability| ability.text().starts_with("Champion a"))
    })
}

/// "When a [subtype] is championed with this creature" (CR 702.72c): a champion ability of this permanent exiled one, judged as
/// it last was on the battlefield (CR 603.10a). A champion sacrificed by that ability and exiled by a replacement (Rest in
/// Peace) is not the direct result of it: that move is a sacrifice. Mistbind Clique (a Faerie) prints it.
pub fn a_subtype_is_championed_with_this<const SUBTYPE: u16>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::ZoneChange { old, from, to, reason: ZoneReason::Exile, .. }
            if from.is(ZoneKind::Battlefield)
                && to.is(ZoneKind::Exile)
                && q.chars(old).has_subtype(word(q, me.source, SUBTYPE))
                && champion_ability_resolving(q, me.source) =>
        {
            Fired::about(Target::Object(old))
        }
        _ => None,
    }
}
