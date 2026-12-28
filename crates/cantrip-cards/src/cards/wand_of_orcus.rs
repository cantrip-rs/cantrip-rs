use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::effects::gain_until_end_of_turn;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::{ENCHANTED_CREATURE_ATTACKS_OR_BLOCKS, EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "It and Zombies you control gain deathtouch until end of turn." (CR 611.2c, 608.2h): the equipped creature the trigger is
/// about and the permanents the Equipment's controller has that are Zombies (CR 612.2), both taken as this resolves and given
/// it together; a Zombie that arrives later doesn't get it.
fn it_and_your_zombies_gain_deathtouch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    let mut gaining: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(zombie)).collect();
    if let Target::Object(it) = item.subject
        && cantrip_mechanics::targets::permanent(g, it)
        && !gaining.contains(&it)
    {
        gaining.push(it);
    }
    instruction(g, |g| {
        for id in gaining {
            gain_until_end_of_turn(g, item.object, id, Keyword::Deathtouch);
        }
    });
    Ok(())
}

/// "Create that many 2/2 black Zombie creature tokens." (CR 111.1, 510.2): as many as the combat damage dealt.
fn that_many_zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ZOMBIE, item.matched_damage_amount())?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            // The matcher reads what the source is attached to, so it is the equipped creature too.
            ENCHANTED_CREATURE_ATTACKS_OR_BLOCKS,
            it_and_your_zombies_gain_deathtouch,
            "Whenever equipped creature attacks or blocks, it and Zombies you control gain deathtouch until end of turn.",
        ),
        triggered(
            EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            that_many_zombies,
            "Whenever equipped creature deals combat damage to a player, create that many 2/2 black Zombie creature tokens.",
        )
        .damage_amount(),
        equip(mana("{3}"), "Equip {3}"),
    ],
    ..oracle::WAND_OF_ORCUS
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
