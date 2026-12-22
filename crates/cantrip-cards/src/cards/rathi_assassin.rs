use cantrip_api::*;
use cantrip_mechanics::{effects, library, lands, targets};
use cantrip_oracle as oracle;

/// "Target tapped nonblack creature" (CR 115.1, 608.2b): tapped both when chosen and when the ability resolves, and not black
/// (CR 105.2) by the color of the Assassin (asker.source).
fn tapped_nonblack_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.obj(id).tapped && {
        let c = q.chars(id);
        c.is(CardType::Creature) && !c.colors.has(q.words(asker.source).color(Color::Black))
    })
}

const TAPPED_NONBLACK_CREATURE: TargetSpec = target(tapped_nonblack_creature);

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{B}{B}, {T}"), effects::destroy_first_target, "{1}{B}{B}, {T}: Destroy target tapped nonblack creature.")
            .targets(&[TAPPED_NONBLACK_CREATURE]),
        ability(
            cost("{3}, {T}"),
            library::search_for_a_subtype_permanent_to_battlefield::<{ lands::sub(Subtype::Mercenary) }, 3>,
            "{3}, {T}: Search your library for a Mercenary permanent card with mana value 3 or less, put it onto the battlefield, then shuffle.",
        ),
    ],
    ..oracle::RATHI_ASSASSIN
};
