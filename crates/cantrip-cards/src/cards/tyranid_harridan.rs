use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 blue Tyranid Gargoyle creature token with flying (CR 111.4).
pub static GARGOYLE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Tyranid Gargoyle)
};

/// "Whenever this creature or another Tyranid you control deals combat damage to a player" (CR 510.2, 603.2, 201.5): this creature
/// whatever its types are, or another with the type as this card's words name it (CR 612.2); once for each creature and player.
fn this_or_another_tyranid_deals_combat_damage(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, .. }
            if *source == me.source || q.chars(*source).has_subtype(q.words(me.source).subtype(Subtype::Tyranid)) =>
        {
            triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)
        }
        _ => None,
    }
}

fn create_a_gargoyle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &GARGOYLE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<4>("Ward {4} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {4}.)"),
        triggered(
            when_asked(EventMask::DAMAGE, this_or_another_tyranid_deals_combat_damage),
            create_a_gargoyle,
            "Shrieking Gargoyles \u{2014} Whenever this creature or another Tyranid you control deals combat damage to a player, create a 1/1 blue Tyranid Gargoyle creature token with flying.",
        ),
    ],
    ..oracle::TYRANID_HARRIDAN
};

pub static EXTRA: &[&CardDef] = &[&GARGOYLE];
