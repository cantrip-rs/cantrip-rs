use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{have_vigilance, plus_pt};
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::attached_creature_dies;
use cantrip_oracle as oracle;

/// "Whenever equipped creature dies, if it was a Human, ..." (CR 603.4, 603.10a): the creature is read as it last existed on the
/// battlefield, and "Human" through the words of the Collar's text (CR 612.2). What it was then cannot change afterwards, so the
/// condition, once true here, is still true as the ability resolves.
fn equipped_human_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, .. } = event else { return None };
    attached_creature_dies(q, source, event).filter(|_| q.chars(*old).has_subtype(q.words(source).subtype(Subtype::Human)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::ZONE_CHANGE, equipped_human_dies),
            tokens::create_a_white_flying_spirit,
            "Whenever equipped creature dies, if it was a Human, create a 1/1 white Spirit creature token with flying.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_vigilance, "Equipped creature gets +1/+0 and has vigilance."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Equipped creature gets +1/+0 and has vigilance.").continues(),
    ],
    ..oracle::AVACYNS_COLLAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
