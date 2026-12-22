use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// A creature the activator controls of the color printed on the source, whose text a text-changing effect may have changed
/// (CR 612.2). It pays a cost of the source's, not its own, so one that came in this turn may pay it (the ruling).
fn creature_you_control_of(q: &dyn Query, asker: &Asker, id: ObjectId, color: Color) -> bool {
    let chars = q.chars(id);
    chars.is(CardType::Creature) && chars.colors.has(q.words(asker.source).color(color)) && q.controller(id) == asker.controller
}

fn untapped_red_creature_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    !q.obj(id).tapped && creature_you_control_of(q, asker, id, Color::Red)
}

fn tapped_blue_creature_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.obj(id).tapped && creature_you_control_of(q, asker, id, Color::Blue)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{U/R}{U/R}, {T}").and(tap_untapped(2, untapped_red_creature_you_control)),
            effects::damage_first_target::<3>,
            "{U/R}{U/R}, {T}, Tap two untapped red creatures you control: This creature deals 3 damage to any target.",
        )
        .targets(&[targets::ANY]),
        ability(
            cost("{U/R}{U/R}, {Q}").and(untap_tapped(2, tapped_blue_creature_you_control)),
            effects::return_first_target_to_hand,
            "{U/R}{U/R}, {Q}, Untap two tapped blue creatures you control: Return target creature to its owner's hand.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::CRACKLEBURR
};
