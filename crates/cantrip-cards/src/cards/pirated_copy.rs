use cantrip_api::*;
use cantrip_mechanics::{copy, effects, same_name};
use cantrip_oracle as oracle;

/// "Whenever this creature or another creature with the same name deals combat damage to a player": whoever controls the other one, by the
/// names both have as the damage is dealt (CR 201.2a, 603.2). Once for each creature that does.
fn it_or_its_namesake_deals_combat_damage_to_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(_), kind, .. }
            if kind.is_combat() && (*source == me.source || (q.chars(*source).is(CardType::Creature) && same_name(q, *source, me.source))) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// The ability the copy's exception adds (CR 707.9a).
pub static EXCEPTION: CardDef = CardDef {
    name: "Pirated Copy (copy exception)",
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, it_or_its_namesake_deals_combat_damage_to_a_player),
        effects::draw_a_card,
        "Whenever this creature or another creature with the same name deals combat damage to a player, you draw a card.",
    )],
    ..CardDef::BLANK
};

/// "You may have this creature enter as a copy of any creature on the battlefield, except it's a Pirate in addition to its other types and it
/// has [the exception's ability]" (CR 614.1c, 707.2, 707.9a-b): a choice, not a target (CR 608.2d). A copy that is no creature card is no
/// Pirate (CR 205.3d; the ruling).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let entering = entry.object;
    copy::enter_as_copy(g, entry, |c| c.is(CardType::Creature), |q, copy| {
        copy.with_subtype(q.words(entering).subtype(Subtype::Pirate)).with_ability(AbilityRef { card: q.card_id(&EXCEPTION), index: 0 })
    })
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::PIRATED_COPY };

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
