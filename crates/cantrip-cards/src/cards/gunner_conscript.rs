use cantrip_api::*;
use cantrip_mechanics::{attach, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 for each Aura and Equipment attached to it" (CR 613.4c, 301.5, 303.4): whoever controls them, counted
/// each time the layer is, so an Aura or Equipment that becomes attached counts at once.
fn plus_one_for_each_aura_and_equipment(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = attach::auras_and_equipment_attached_to(q, source) as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "When this creature dies, if it was enchanted" (CR 603.10a, 303.4b): a look-back trigger, so the question is asked of the
/// creature as it last was on the battlefield. `battlefield_source_is_enchanted` is that question for a battlefield source:
/// enchanted now, or when it last left, an Aura that left with it included. An Aura that had already left, or moved to another
/// creature, does not count (CR 400.7, 704.5m). Only Auras are asked here; the Equipment check is its own trigger.
fn dies_if_it_was_enchanted(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::this_dies(q, source, event)?;
    if q.battlefield_source_is_enchanted(source) { Fired::PLAIN } else { None }
}

/// "When this creature dies, if it was equipped" (CR 603.10a, 301.5a): a look-back trigger, so the question is asked of the
/// battlefield as it was just before the event: Equipment that left with the creature counts, and so does Equipment that stays.
fn dies_if_it_was_equipped(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::this_dies(q, source, event)?;
    if attach::was_equipped(q, source) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::ZONE_CHANGE, dies_if_it_was_enchanted),
            tokens::create_a_junk_token,
            "When this creature dies, if it was enchanted, create a Junk token.",
        ),
        triggered(
            when(EventMask::ZONE_CHANGE, dies_if_it_was_equipped),
            tokens::create_a_junk_token,
            "When this creature dies, if it was equipped, create a Junk token.",
        ),
    ],
    statics: &[
        static_ability(
            Layer::PtModify,
            statics::itself,
            plus_one_for_each_aura_and_equipment,
            "This creature gets +1/+1 for each Aura and Equipment attached to it.",
        ),
    ],
    ..oracle::GUNNER_CONSCRIPT
};

pub static EXTRA: &[&CardDef] = &[&tokens::JUNK];
