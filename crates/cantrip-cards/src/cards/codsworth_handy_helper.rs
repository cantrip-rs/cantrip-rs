use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, triggers};
use cantrip_oracle as oracle;

const WARD: AbilityDef = triggers::ward::<2>("Ward {2} (Whenever this permanent becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)");

/// "Commanders you control" (CR 903.3, 903.3d): every permanent the source's controller controls that was designated a
/// commander, whoever owns it; a copy of one is none.
fn commanders_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    q.state().obj(affected).commander && q.controller(affected) == q.controller(source)
}

/// "Target Aura or Equipment you control" (CR 115.1), the subtypes read through this card's words (CR 612.2).
fn aura_or_equipment_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let words = q.words(asker.source);
    matches!(t, Target::Object(id) if targets::permanent(q, id)
        && q.controller(id) == asker.controller
        && (q.chars(id).has_subtype(words.subtype(Subtype::Aura)) || q.chars(id).has_subtype(words.subtype(Subtype::Equipment))))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP,
            add_n(Mana::W, 2).only_for(ManaRestriction::Subtypes(SubtypeSpells::of_any(&[Subtype::Aura, Subtype::Equipment]))),
            "{T}: Add {W}{W}. Spend this mana only to cast Aura and/or Equipment spells.",
        ),
        ability(
            TAP,
            attach::attach_first_target_to_second,
            "{T}: Attach target Aura or Equipment you control to target creature you control. Activate only as a sorcery.",
        )
        .targets(&[target(aura_or_equipment_you_control), targets::CREATURE_YOU_CONTROL])
        .sorcery_speed(),
    ],
    delayed: &[WARD],
    statics: &[static_ability(Layer::Ability, commanders_you_control, statics::grant_delayed_ability, "Commanders you control have ward {2}.")],
    ..oracle::CODSWORTH_HANDY_HELPER
};
