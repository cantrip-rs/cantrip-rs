use cantrip_api::*;
use cantrip_mechanics::{choose_color, flashback, prevention, untapped_white_creature_you_control};
use cantrip_oracle as oracle;

/// "Prevent all damage that sources of the color of your choice would deal this turn" (CR 615.1, 105.4), for the color `Color::ALL` has at
/// `COLOR`: the source's color as it deals the damage (`Query::damage_source_chars`), so one that becomes that color later this turn is
/// stopped and one that is that color no longer is not. The chosen color is no word of this card's text.
fn from_a_source_of_the_color<const COLOR: usize>(q: &dyn Query, _: &Asker, _: ObjectId, damage: &DamageEvent) -> bool {
    q.damage_source_chars(damage.source).colors.has(Color::ALL[COLOR])
}

const fn from_sources_of<const COLOR: usize>(hint: &'static str) -> GrantedPreventionDef {
    GrantedPreventionDef {
        hint,
        damage: "damage",
        of_it: None,
        applies: from_a_source_of_the_color::<COLOR>,
        portion: None,
        then: None,
        gain_prevented: false,
        text: "Prevent all damage that sources of the color of your choice would deal this turn.",
    }
}

/// The color is chosen as this resolves (CR 608.2d).
fn prevent_damage_from_a_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = choose_color(g, item.controller, item.object)?;
    if let Some(index) = Color::ALL.iter().position(|&color| color == chosen) {
        prevention::this_turn(g, item, Target::None, index as u8, Shield::All);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevent_damage_from_a_color),
    ways: &[flashback::way(tap_untapped(1, untapped_white_creature_you_control), "Flashback\u{2014}Tap an untapped white creature you control. (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    granted_preventions: &[
        from_sources_of::<0>("Prevent all damage white sources would deal this turn"),
        from_sources_of::<1>("Prevent all damage blue sources would deal this turn"),
        from_sources_of::<2>("Prevent all damage black sources would deal this turn"),
        from_sources_of::<3>("Prevent all damage red sources would deal this turn"),
        from_sources_of::<4>("Prevent all damage green sources would deal this turn"),
    ],
    ..oracle::PRISMATIC_STRANDS
};
