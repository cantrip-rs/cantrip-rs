use cantrip_api::*;
use cantrip_mechanics::{Animation, animate};
use cantrip_oracle as oracle;

/// "This land becomes a 3/3 Citizen creature with vigilance until end of turn. It's still a land" (CR 205.1b, 611.2a): types added in
/// layer 4, vigilance in layer 6, base power and toughness in layer 7b.
fn becomes_a_citizen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let citizen = [g.words(item.object).subtype(Subtype::Citizen)];
    let animation = Animation {
        power: 3,
        toughness: 3,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &citizen,
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Vigilance]),
        ability: None,
    };
    animate(g, item.object, item.object, &animation, Duration::EndOfTurn);
    Ok(())
}

/// "This ability costs {1} less to activate for each legendary creature and planeswalker you control" (CR 601.2f, 602.2b): each
/// legendary permanent that is either or both counts once (the 2019-05-03 ruling), and only generic mana is reduced (CR 118.7a).
fn less_for_each_legend(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    let legend = |&id: &ObjectId| {
        let chars = q.chars(id);
        chars.supertypes.legendary && (chars.is(CardType::Creature) || chars.is(CardType::Planeswalker))
    };
    CostDelta::less(q.permanents_of(asker.controller).iter().filter(|id| legend(id)).count() as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{4}"),
            becomes_a_citizen,
            "{4}: This land becomes a 3/3 Citizen creature with vigilance until end of turn. It's still a land. This ability costs {1} less to activate for each legendary creature and planeswalker you control.",
        )
        .cost_change(less_for_each_legend),
    ],
    ..oracle::MOBILIZED_DISTRICT
};
