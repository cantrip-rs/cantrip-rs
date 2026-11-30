use cantrip_api::*;
use cantrip_mechanics::triggers::LANDFALL;
use cantrip_mechanics::{effects, lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "create a 5/5 red and green Elemental creature token." (CR 111.1, 701.7a): one, under the ability's controller as it
/// resolves (CR 603.3a); its colours and creature type are the token's own characteristics (CR 111.4).
fn create_a_red_green_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELEMENTAL_5_5_RED_GREEN, 1)?;
    Ok(())
}

/// "Whenever Omnath or another Elemental you control dies" (CR 700.4, 603.10a): a leaves-the-battlefield ability, looked back on,
/// so Omnath dying together with other Elementals triggers once for each of them and once for itself. Another permanent's
/// creature type is read as it last existed on the battlefield, through the words of Omnath's text (CR 612); Omnath triggers on its
/// own death whatever its creature types were then.
fn omnath_or_another_elemental_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_dies(q, me.source, event).or_else(|| triggers::another_of_subtype_you_control_dies::<{ lands::sub(Subtype::Elemental) }>(q, me, event))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            LANDFALL,
            create_a_red_green_elemental,
            "Landfall \u{2014} Whenever a land you control enters, create a 5/5 red and green Elemental creature token.",
        ),
        // "Omnath deals 3 damage to any target." (CR 120.3, 113.7a): Omnath is the source even after it has left the battlefield,
        // dealing the damage as it last existed there.
        triggered(
            when_asked(EventMask::ZONE_CHANGE, omnath_or_another_elemental_you_control_dies),
            effects::damage_first_target::<3>,
            "Whenever Omnath or another Elemental you control dies, Omnath deals 3 damage to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::OMNATH_LOCUS_OF_RAGE
};
pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_5_5_RED_GREEN];
