//! "If {C}{C} was spent to cast it": the intervening "if" of the Elemental Incarnations of Modern Horizons 3 (Vibrance,
//! Wistfulness, Deceit). The mana is counted over the whole payment of the spell (CR 601.2h, 106.1b): mana of that color
//! spent on generic costs and on an evoke cost counts too, and a third mana of the color changes nothing. A permanent that
//! was not cast (put onto the battlefield by an effect, or a copy of a spell, CR 707.10) had nothing spent, and a permanent
//! that copies one has what it was cast with, not what it copies (CR 707.2).

use cantrip_api::*;

/// Whether at least two mana of the kind `M` (a `Mana` as `u8`: `spent::two::<{ Mana::U as u8 }>`) were spent to cast the
/// source of the ability. Read from the object the ability came from, so it still answers when that has left the
/// battlefield (CR 113.7a).
pub fn two<const M: u8>(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).spent.get(Mana::ALL[M as usize]) >= 2
}

/// Whether at least one mana of the kind `M` (`spent::one::<{ Mana::U as u8 }>`) was spent to cast the source of the ability, read
/// as `two` reads it. "If {U} was spent to cast it" (CR 601.2h, 603.4): Ogre Savant prints it.
pub fn one<const M: u8>(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).spent.get(Mana::ALL[M as usize]) >= 1
}

/// "When this creature enters, sacrifice it unless {C} was spent to cast it" (CR 608.2c, 601.2h, 701.21a): when the ability
/// resolves, its controller sacrifices the permanent it came from unless at least one mana of the kind `M` (a `Mana` as `u8`:
/// `spent::sacrifice_this_unless_spent::<{ Mana::W as u8 }>`) was spent to cast it. The mana is read from the object, so it
/// still answers when the permanent has left the battlefield (CR 113.7a); a permanent put onto the battlefield without being
/// cast has had nothing spent, and is sacrificed. Court Hussar, Patagia Viper, Squealing Devil, Plaxmanta, Azorius Herald and
/// Crypt Champion print it.
pub fn sacrifice_this_unless_spent<const M: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.obj(item.object).spent.get(Mana::ALL[M as usize]) < 1 {
        g.sacrifice(item.controller, &[item.object]);
    }
    Ok(())
}

/// Converge (an ability word, CR 207.2c): "This creature enters with a +1/+1 counter on it for each color of mana spent to cast
/// it", the `enters` replacement (CR 614.1c, 122.6) that puts one counter on it for each color `sunburst::colors_spent` finds. A
/// creature put onto the battlefield without being cast has had no mana spent, so it enters with none. Magmablood Archaic,
/// Wildgrowth Archaic and Rancorous Archaic print it.
pub fn enters_with_a_plus_one_counter_for_each_color_spent(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    enters_with_a_counter_for_each_color_spent(g, entering, CounterKind::PlusOne)
}

/// Converge (CR 207.2c): "This [permanent] enters with a [kind] counter on it for each color of mana spent to cast it", as
/// `enters_with_a_plus_one_counter_for_each_color_spent` puts +1/+1 counters. Prism Array (crystal) prints it.
pub fn enters_with_a_counter_for_each_color_spent(g: &mut dyn Game, entering: &mut Entering, kind: CounterKind) -> Result<(), Suspend> {
    let colors = crate::sunburst::colors_spent(g, entering.object) as i32;
    entering.counters[kind as usize] += colors;
    Ok(())
}

/// Adamant (an ability word, CR 207.2c): "if at least three [color] mana was spent to cast this spell". `M` is the kind of mana as a
/// `Mana` (`spent::three::<{ Mana::R as u8 }>`), colorless included, counted over the whole payment, generic costs too (CR 601.2h).
/// A copy of the spell was not cast and has had nothing spent (CR 707.10). Slaying Fire, Outmuscle and Unexplained Vision print it
/// of a color, Desecrate Reality of colorless mana. The color is a color word of the object's text, read through text changes (CR 612.1,
/// 612.2); "colorless" is none.
pub fn three<const M: u8>(q: &dyn Query, object: ObjectId) -> bool {
    let printed = Mana::ALL[M as usize];
    let mana = printed.color().map_or(printed, |color| q.words(object).color(color).mana());
    q.obj(object).spent.get(mana) >= 3
}

/// Adamant for any one color (CR 207.2c): "if at least three mana of the same color was spent to cast" the object. Three of one color,
/// whichever it is, not three colors; colorless is not a color (CR 105.1), so three colorless mana are not enough. An object that was not
/// cast has had nothing spent (CR 601.2h). Henge Walker and Clockwork Servant print it.
pub fn three_of_one_color(q: &dyn Query, object: ObjectId) -> bool {
    let spent = q.obj(object).spent;
    [Mana::W, Mana::U, Mana::B, Mana::R, Mana::G].iter().any(|&color| spent.get(color) >= 3)
}

/// Adamant (an ability word, CR 207.2c): "If at least three [color] mana was spent to cast this spell, this creature enters with a
/// +1/+1 counter on it" (CR 614.1c, 122.6). `M` is the colour as a `Mana` (`spent::adamant_plus_one_counter::<{ Mana::G as u8 }>`):
/// the mana of that colour spent on the payment of the spell (CR 601.2h), a count of three or more. A creature put onto the
/// battlefield without being cast, or a copy of one (CR 707.10), has had no mana spent, so it enters with none. Garenbrig, Locthwain,
/// Ardenvale, Vantress and Embereth Paladin print it.
pub fn adamant_plus_one_counter<const M: u8>(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    if three::<M>(g, entering.object) {
        entering.counters[CounterKind::PlusOne as usize] += 1;
    }
    Ok(())
}

/// Opus (an ability word, CR 207.2c): "if five or more mana was spent to cast that spell", where the spell is the one the
/// ability triggered on (`item.subject`). Its mana spent (CR 601.2h) is read from the spell's own object, so it still answers once
/// the spell has been countered or has left the stack (CR 608.2h); a spell cast without paying its mana cost has had none spent.
/// Colorstorm Stallion and Molten-Core Maestro print it.
pub fn five_or_more_mana_spent_on_the_spell(q: &dyn Query, item: &StackItem) -> bool {
    matches!(item.subject, Target::Object(spell) if q.obj(spell).spent.total() >= 5)
}

/// "Whenever an opponent casts a spell, if no mana was spent to cast it" (CR 603.2, 603.4, 601.2h), about the spell: mana spent on
/// any of its costs counts, an additional or alternative cost's too, and a spell copied onto the stack was not cast. What was
/// spent is settled as the spell is cast, so the "if" is asked here once. Boromir, Warden of the Tower and Lavinia, Azorius
/// Renegade print it.
pub fn an_opponent_casts_a_spell_without_spending_mana(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, player, .. } if q.state().opponents(me.controller).any(|o| o == player) && q.obj(spell).spent.total() == 0 => {
            Fired::about(Target::Object(spell))
        }
        _ => None,
    }
}

/// "The amount of mana spent to cast [the spell] was less than its mana value" (CR 601.2h, 202.3): all of the payment, additional
/// costs too, against the mana value with X as chosen (CR 202.3e), so a spell cast for an alternative cost, with a cost reduction
/// or for free has had less spent than its value; a copy was not cast and has had nothing spent (CR 707.10). Read from the spell's own
/// object, so it still answers once the spell has been countered or has left the stack. Tokka & Rahzar, Terrible Twos and Unravel
/// print it.
pub fn less_than_its_mana_value(q: &dyn Query, spell: ObjectId) -> bool {
    q.obj(spell).spent.total() < q.mana_value(spell)
}

/// "If mana from a Treasure was spent to cast [the spell]" (CR 601.2h, 106.3): some of the mana paid for the spell, additional
/// costs too, was produced by a permanent that was a Treasure as it produced it (`History::mana_from_spent_to_cast`): one
/// sacrificed for its mana as it last was on the battlefield (CR 608.2h), one that is something else by now as it was then. A
/// copy was not cast and had nothing spent (CR 707.10), and a spell cast without spending mana has none. Read from the history
/// of the payment, so it still answers once the spell has left the stack. Smaug, Wicked Worm and Mastermind Plum print it as a
/// trigger condition.
pub fn mana_from_a_treasure_spent_to_cast(q: &dyn Query, spell: ObjectId) -> bool {
    q.history().mana_from_spent_to_cast(spell, SourceKind::Treasure) > 0
}

/// "When this creature enters, if mana from a Treasure was spent to cast it" (CR 603.4): `mana_from_a_treasure_spent_to_cast` of
/// the spell the source of the ability was (`history::cast_of`), as an intervening "if" (`AbilityDef::condition`). Nothing was
/// spent on a permanent that was not cast. Hired Hexblade, Jaded Sell-Sword and Marut print it.
pub fn mana_from_a_treasure_spent_to_cast_this(q: &dyn Query, me: &Asker) -> bool {
    crate::history::cast_of(q, me.source).is_some_and(|cast| mana_from_a_treasure_spent_to_cast(q, cast.spell))
}

/// "If mana from a Treasure was spent to activate this ability" (CR 601.2h by way of 602.2b): some of the mana paid for the
/// activation of `item`, the resolving ability, was made by a permanent that was a Treasure as it made it, whoever made or owns
/// it. A copy of the ability was not paid for (CR 707.10). Forsworn Paladin and Jetmir's Fixer print it.
pub fn mana_from_a_treasure_spent_to_activate(q: &dyn Query, item: &StackItem) -> bool {
    crate::history::activated_at(q, item).is_some_and(|end| crate::history::mana_from_spent_activating(q, end, item.object, SourceKind::Treasure) > 0)
}

/// "Whenever you cast a spell, if mana from a Treasure was spent to cast it" (CR 603.2, 603.4): a spell its controller cast, paid
/// for in part with mana from a Treasure. The payment is over before the trigger, and nothing changes it afterwards, so the
/// condition asked as it triggers is the one asked as it resolves. Smaug, Wicked Worm and Mastermind Plum print it.
pub fn you_cast_a_spell_with_mana_from_a_treasure(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && mana_from_a_treasure_spent_to_cast(q, *spell) => Fired::PLAIN,
        _ => None,
    }
}
