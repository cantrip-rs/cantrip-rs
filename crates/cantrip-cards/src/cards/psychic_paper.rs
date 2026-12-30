use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, equipped_creature_cant_be_blocked};
use cantrip_mechanics::{chosen_type, statics, triggers};
use cantrip_oracle as oracle;

const DISGUISE: &str =
    "Equipped creature has ward {1}, it can't be blocked, and its name and creature type are the last chosen name and creature type.";

/// "As this Equipment becomes attached to a creature, choose a creature card name and a creature type." (CR 201.4, 205.3m): each time,
/// so the static ability always finds the last ones chosen (CR 607.2d). An unscripted player keeps the creature's own name.
fn choose_name_and_type(g: &mut dyn Game, me: &Asker, host: ObjectId) -> Result<(), Suspend> {
    let suggestion = (!g.obj(host).face_down).then(|| g.chars(host).card);
    let ask = RequestKind::ChooseName { source: me.source, looked_at: Vec::new(), suggestion, kind: NameKind::CREATURE };
    let Answer::Name(Some(name)) = g.ask(me.controller, ask)? else { return Ok(()) };
    let creature_type = chosen_type::creature_type_now(g, me.controller, me.source)?;
    let by = g.linked_to(me);
    g.remember_chosen_name(by, name);
    g.remember_chosen(by, ChosenValue::Subtype(creature_type));
    Ok(())
}

/// "Its name ... [is] the last chosen name" (CR 612.8, layer 3): it has no other.
fn named_the_chosen_name(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(name) = view.state().chosen_card(view.linked_to(source)) {
        chars.set_name(view.cards().get(name).name);
    }
}

/// "Its ... creature type [is] the last chosen ... creature type" (CR 205.1a, layer 4): in place of its other creature types, while
/// its card types and their other subtypes stay.
fn of_the_chosen_creature_type(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(chosen) = view.state().chosen_subtype(view.linked_to(source)) {
        chars.subtypes = chars.subtypes.minus(SubtypeSet::CREATURE_TYPES).with(chosen);
    }
}

pub static CARD: CardDef = CardDef {
    as_attached: Some(choose_name_and_type),
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    block_rules: &[equipped_creature_cant_be_blocked],
    statics: &[
        static_ability(Layer::Text, attached_object, named_the_chosen_name, DISGUISE),
        static_ability(Layer::Type, attached_object, of_the_chosen_creature_type, DISGUISE).continues(),
        static_ability(Layer::Ability, attached_object, statics::grant_delayed_ability, DISGUISE).continues(),
    ],
    delayed: &[triggers::ward::<1>("Ward {1}")],
    ..oracle::PSYCHIC_PAPER
};
