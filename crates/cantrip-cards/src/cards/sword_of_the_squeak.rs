use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, may_attach_to};
use cantrip_oracle as oracle;

/// "Equipped creature gets +1/+1 for each creature you control with base power or toughness 1." (CR 208.4b, 613.4c): the base
/// values as layers 7a and 7b left them (`Chars::base_power`), read in 7c; "you" is the Sword's controller.
fn plus_one_for_each_small_creature(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let you = view.controller(source);
    let count = view
        .state()
        .battlefield()
        .iter()
        .filter(|&&id| {
            let it = view.chars(id);
            view.controller(id) == you && it.is(CardType::Creature) && (it.base_power == Some(1) || it.base_toughness == Some(1))
        })
        .count() as i32;
    chars.power = chars.power.map(|p| p + count);
    chars.toughness = chars.toughness.map(|t| t + count);
}

/// "Whenever a Hamster, Mouse, Rat, or Squirrel you control enters" (CR 603.6a): a permanent of any of those creature types,
/// the words read through the Sword's text (CR 612.2). The entering permanent is what the ability is about.
fn hamster_mouse_rat_or_squirrel_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { new, to, .. } = event else { return None };
    if !to.is(ZoneKind::Battlefield) || q.controller(*new) != me.controller {
        return None;
    }
    let words = q.words(me.source);
    let entered = q.chars(*new);
    let one_of_them = [Subtype::Hamster, Subtype::Mouse, Subtype::Rat, Subtype::Squirrel].into_iter().any(|s| entered.has_subtype(words.subtype(s)));
    if one_of_them { Fired::about(Target::Object(*new)) } else { None }
}

/// "You may attach this Equipment to that creature." (CR 701.3a, 608.2d): asked as the ability resolves.
fn may_attach_this_to_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    may_attach_to(g, item.controller, item.object, creature, Purpose::Attach)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, hamster_mouse_rat_or_squirrel_you_control_enters),
            may_attach_this_to_that_creature,
            "Whenever a Hamster, Mouse, Rat, or Squirrel you control enters, you may attach this Equipment to that creature.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_one_for_each_small_creature,
        "Equipped creature gets +1/+1 for each creature you control with base power or toughness 1.",
    )],
    ..oracle::SWORD_OF_THE_SQUEAK
};
