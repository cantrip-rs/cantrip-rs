use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Other nonblack creatures you control" (CR 613.4c): judged on what the earlier layers made the object, black a word of the
/// text (CR 612.2).
fn other_nonblack_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::other_creatures_you_control(q, source, affected, so_far) && !so_far.colors.has(q.words(source).color(Color::Black))
}

/// "Players can't pay life or sacrifice creatures to cast spells or activate abilities" (CR 101.2, 118.3, 601.2h, 602.2b): every
/// player, every spell and activated ability, mana abilities included; a noncreature permanent may still be sacrificed, and 0
/// life paid (CR 119.4b); what a resolving spell or ability has a player pay is untouched (the rulings).
fn no_life_or_creature_sacrifices(q: &dyn Query, _: &Asker, _: PlayerId, _: CostFor, payment: CostPayment) -> bool {
    match payment {
        CostPayment::Life => true,
        CostPayment::Sacrifice(permanent) => q.chars(permanent).is(CardType::Creature),
        CostPayment::BeamUp(_) => false,
    }
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_nonblack_creatures_you_control,
        statics::plus_pt::<1, 1>,
        "Other nonblack creatures you control get +1/+1.",
    )],
    cost_bans: &[no_life_or_creature_sacrifices],
    ..oracle::ANGEL_OF_JUBILATION
};
