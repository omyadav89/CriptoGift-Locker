# CryptoGiftLocker Smart Contract

A Soroban smart contract for creating time-locked crypto gifts on the Stellar blockchain. Send personalized gifts that can only be claimed by the recipient after a specified unlock time.

## Overview

CryptoGiftLocker enables users to create thoughtful, time-locked gifts for special occasions. Whether it's a birthday surprise, holiday present, or commemorative gift, this contract ensures that gifts remain locked until the perfect moment, adding an element of anticipation and celebration to crypto gifting.

## Features

- **Time-Locked Gifts**: Create gifts that unlock at a specific future date and time
- **Personalized Messages**: Include custom messages with each gift
- **Secure Claims**: Only designated recipients can claim their gifts
- **Unlock Status Checking**: Query whether a gift is ready to be claimed
- **Immutable Records**: All gifts permanently recorded on the blockchain
- **Authorization Controls**: Sender and recipient authentication for security

## Data Structure

### Gift
```rust
pub struct Gift {
    pub gift_id: u64,           // Unique gift identifier
    pub sender: Address,        // Sender's wallet address
    pub recipient: Address,     // Recipient's wallet address
    pub message: String,        // Personal message attached to gift
    pub unlock_time: u64,       // Unix timestamp when gift becomes claimable
    pub is_claimed: bool,       // Whether gift has been claimed
}
```

## Contract Details
- Contract Address: CARD237TAAQHOKUTXAEXCC3XHKPXNXWXLIRLGGRMQELWD5X55B3BGPDL
![alt text](image.png)

## Functions

### `create_gift`
Creates a new time-locked gift for a recipient.

**Parameters:**
- `sender: Address` - Sender's wallet address (must authorize)
- `recipient: Address` - Recipient's wallet address
- `message: String` - Personal message to include with the gift
- `unlock_time: u64` - Unix timestamp when gift becomes claimable

**Returns:** `u64` - The newly created gift ID

**Authorization:** Requires sender's signature

**Requirements:**
- Unlock time must be in the future (greater than current timestamp)
- Sender must authorize the transaction

**Example:**
```rust
// Create a gift that unlocks in 7 days
let current_time = env.ledger().timestamp();
let unlock_time = current_time + (7 * 24 * 60 * 60); // 7 days in seconds

let gift_id = create_gift(
    env,
    sender_address,
    recipient_address,
    String::from_str(&env, "Happy Birthday! 🎉"),
    unlock_time
);
```

**Common Unlock Time Calculations:**
```rust
let current_time = env.ledger().timestamp();

// 1 hour from now
let one_hour = current_time + 3600;

// 1 day from now
let one_day = current_time + 86400;

// 1 week from now
let one_week = current_time + (7 * 86400);

// 1 month from now (30 days)
let one_month = current_time + (30 * 86400);

// 1 year from now (365 days)
let one_year = current_time + (365 * 86400);
```

### `claim_gift`
Allows a recipient to claim their gift after the unlock time has passed.

**Parameters:**
- `gift_id: u64` - The gift ID to claim
- `recipient: Address` - Recipient's wallet address (must authorize)

**Authorization:** Requires recipient's signature

**Requirements:**
- Gift must exist
- Caller must be the designated recipient
- Gift must not have been claimed already
- Current time must be at or after unlock_time

**Example:**
```rust
// Recipient claims their gift
claim_gift(env, gift_id, recipient_address);
```

**Effects:**
- Marks gift as claimed (is_claimed = true)
- In production, would transfer locked assets to recipient

**Note:** This function currently marks the gift as claimed. In production, integrate with token contracts to handle actual asset transfers.

### `view_gift`
Retrieves complete details of a specific gift.

**Parameters:**
- `gift_id: u64` - The gift ID to query

**Returns:** `Gift` - Complete gift details

**Example:**
```rust
let gift = view_gift(env, gift_id);

if gift.gift_id == 0 {
    // Gift not found
} else {
    log!("From: {}", gift.sender);
    log!("To: {}", gift.recipient);
    log!("Message: {}", gift.message);
    log!("Unlock time: {}", gift.unlock_time);
    log!("Claimed: {}", gift.is_claimed);
}
```

**Note:** Returns a Gift with `gift_id: 0` if the gift doesn't exist. Always check this field to verify the gift was found.

### `is_unlocked`
Checks whether a gift is currently unlocked and available to claim.

**Parameters:**
- `gift_id: u64` - The gift ID to check

**Returns:** `bool` - `true` if gift exists, is unlocked, and hasn't been claimed; `false` otherwise

**Example:**
```rust
if is_unlocked(env, gift_id) {
    // Gift is ready to be claimed
    claim_gift(env, gift_id, recipient_address);
} else {
    // Gift is either locked, claimed, or doesn't exist
    let gift = view_gift(env, gift_id);
    if gift.is_claimed {
        log!("Gift already claimed");
    } else {
        log!("Gift still locked until: {}", gift.unlock_time);
    }
}
```

**Use Cases:**
- Frontend display logic
- Determining claim eligibility
- User notifications

## Gift Lifecycle

```
1. CREATE GIFT
   ├─ Sender creates gift with future unlock time
   ├─ Personal message attached
   ├─ Recipient designated
   └─ Status: Locked, Unclaimed

2. WAITING PERIOD
   ├─ Gift stored securely on-chain
   ├─ Countdown to unlock time
   └─ Status: Locked, Unclaimed

3. UNLOCK TIME REACHED
   ├─ Gift becomes claimable
   ├─ Recipient can view and claim
   └─ Status: Unlocked, Unclaimed

4. CLAIM GIFT
   ├─ Recipient claims gift
   ├─ Assets transferred
   └─ Status: Unlocked, Claimed
```

## Usage Workflow

### Scenario: Birthday Gift

```rust
// 1. Alice creates a birthday gift for Bob (unlocks on his birthday)
let bob_birthday = 1735689600; // January 1, 2025, 00:00:00 UTC
let gift_id = create_gift(
    env.clone(),
    alice_address,
    bob_address,
    String::from_str(&env, "Happy Birthday Bob! Here's your crypto gift! 🎂"),
    bob_birthday
);

// 2. Bob checks his gift status before the unlock time
let is_ready = is_unlocked(env.clone(), gift_id);
// Returns: false (still locked)

let gift = view_gift(env.clone(), gift_id);
log!("Gift unlocks at: {}", gift.unlock_time);
log!("Message: {}", gift.message);

// 3. On his birthday, Bob checks again
let is_ready = is_unlocked(env.clone(), gift_id);
// Returns: true (now unlocked!)

// 4. Bob claims his birthday gift
claim_gift(env.clone(), gift_id, bob_address);

// 5. Verify gift was claimed
let gift = view_gift(env.clone(), gift_id);
assert!(gift.is_claimed);
```

### Scenario: Holiday Surprise

```rust
// Create a Christmas gift (December 25, 2024)
let christmas = 1735084800; // December 25, 2024, 00:00:00 UTC
let gift_id = create_gift(
    env,
    sender,
    recipient,
    String::from_str(&env, "Merry Christmas! 🎄"),
    christmas
);
```

### Scenario: Anniversary Gift

```rust
// Create an anniversary gift (unlock in 1 year)
let current_time = env.ledger().timestamp();
let one_year_later = current_time + (365 * 86400);

let gift_id = create_gift(
    env,
    spouse_sender,
    spouse_recipient,
    String::from_str(&env, "Happy Anniversary! One year of amazing memories ❤️"),
    one_year_later
);
```

## Timestamp Format

The contract uses Unix timestamps (seconds since January 1, 1970, 00:00:00 UTC).

**Converting dates to Unix timestamps:**

| Duration | Seconds | Calculation |
|----------|---------|-------------|
| 1 hour | 3,600 | 60 × 60 |
| 1 day | 86,400 | 24 × 60 × 60 |
| 1 week | 604,800 | 7 × 86,400 |
| 30 days | 2,592,000 | 30 × 86,400 |
| 1 year | 31,536,000 | 365 × 86,400 |

**Online converters:** Use tools like [epochconverter.com](https://www.epochconverter.com/) to convert specific dates to Unix timestamps.

## Security Features

- **Authentication Required**: Both sender and recipient must authorize their respective actions
- **Time Validation**: Prevents creating gifts with past unlock times
- **Recipient Verification**: Only designated recipients can claim gifts
- **Double-Claim Prevention**: Gifts can only be claimed once
- **Immutable Records**: Gift details cannot be altered after creation

## Error Handling

| Error Message | Cause | Solution |
|--------------|-------|----------|
| "Unlock time must be in the future" | unlock_time ≤ current time | Set unlock time to future timestamp |
| "Gift not found" | Invalid gift_id | Verify gift_id exists |
| "Unauthorized: You are not the recipient" | Wrong address claiming | Only recipient can claim |
| "Gift already claimed" | Attempting to re-claim | Gift can only be claimed once |
| "Gift is still locked" | Claiming before unlock_time | Wait until unlock time passes |

## Storage

The contract uses instance storage with:
- **TTL Extension**: 17,280 ledgers (~30 days) for data persistence
- **Gift Counter**: Tracks total number of gifts created
- **Individual Gifts**: Indexed by gift_id
- **Extended TTL**: Storage extended on both creation and claim operations

## Production Considerations

For production deployment, implement:

### 1. Token/Asset Integration

```rust
// Store asset information
pub struct Gift {
    // ... existing fields
    pub token_address: Address,    // Token contract address
    pub amount: i128,              // Amount of tokens locked
}

// Lock assets on creation
pub fn create_gift(..., token: Address, amount: i128) -> u64 {
    // Transfer tokens from sender to contract
    token_client.transfer(&sender, &env.current_contract_address(), &amount);
    // ... rest of creation logic
}

// Release assets on claim
pub fn claim_gift(...) {
    // ... verification logic
    // Transfer tokens from contract to recipient
    token_client.transfer(&env.current_contract_address(), &recipient, &gift.amount);
}
```

### 2. Multi-Asset Support

```rust
pub enum AssetType {
    Native,              // XLM
    Token(Address),      // Custom tokens
    NFT(Address, u64),  // NFT with token ID
}

pub struct Gift {
    // ... existing fields
    pub asset: AssetType,
    pub amount: i128,
}
```

### 3. Gift Cancellation

```rust
// Allow sender to cancel unclaimed gifts before unlock time
pub fn cancel_gift(env: Env, gift_id: u64, sender: Address) {
    sender.require_auth();
    
    let gift = Self::view_gift(env.clone(), gift_id);
    
    // Verify sender
    if gift.sender != sender {
        panic!("Only sender can cancel");
    }
    
    // Check not claimed and still locked
    if gift.is_claimed {
        panic!("Gift already claimed");
    }
    
    let current_time = env.ledger().timestamp();
    if current_time >= gift.unlock_time {
        panic!("Cannot cancel after unlock time");
    }
    
    // Return assets to sender
    // Mark as cancelled
}
```

### 4. Gift Notifications

```rust
pub struct Gift {
    // ... existing fields
    pub notification_sent: bool,
    pub notification_time: u64,  // Time to notify recipient
}
```

### 5. Recurring Gifts

```rust
pub struct RecurringGift {
    pub base_gift_id: u64,
    pub frequency: u64,          // in seconds (monthly, yearly, etc.)
    pub occurrences_remaining: u64,
    pub next_unlock_time: u64,
}
```

## Use Cases

- **Birthday Gifts**: Time-locked presents that unlock on birthdays
- **Holiday Surprises**: Christmas, New Year's, Valentine's Day gifts
- **Anniversaries**: Celebrate milestones with scheduled gifts
- **Graduation Gifts**: Unlock on graduation day
- **Baby Birth**: Gifts that unlock when child reaches certain age
- **Achievement Rewards**: Time-locked rewards for completed goals
- **Savings Goals**: Self-gifting for future milestones
- **Estate Planning**: Timed inheritance distributions
- **Business Milestones**: Employee rewards unlocking at specific dates
- **Subscription Gifts**: Periodic gifting with unlock schedules

## Best Practices

### For Senders
- Double-check recipient addresses before creating gifts
- Set unlock times with timezone considerations
- Include meaningful, personal messages
- Consider the recipient's circumstances and needs
- Keep a record of gift_ids for tracking

### For Recipients
- Check gift status periodically as unlock time approaches
- Claim gifts promptly after unlock to avoid storage expiration
- Securely store authentication credentials
- Verify gift details before claiming

### For Developers
- Implement proper error handling and user feedback
- Display countdown timers for locked gifts
- Show clear unlock dates in user's local timezone
- Provide gift history and tracking features
- Implement notifications when gifts unlock

## Frontend Integration Example

```javascript
// Check if gift is ready to claim
const checkGiftStatus = async (giftId) => {
    const isUnlocked = await contract.is_unlocked({ gift_id: giftId });
    
    if (isUnlocked) {
        return "Ready to claim! 🎁";
    }
    
    const gift = await contract.view_gift({ gift_id: giftId });
    const unlockDate = new Date(gift.unlock_time * 1000);
    const timeRemaining = unlockDate - Date.now();
    
    return `Unlocks in ${formatDuration(timeRemaining)}`;
};
```

## Development

Built using:
- Soroban SDK
- Rust (no_std environment)
- Stellar blockchain

## Future Enhancements

1. **Gift Wrapping**: Optional privacy features hiding gift details until unlock
2. **Gift Groups**: Create multiple gifts with coordinated unlock times
3. **Conditional Unlocks**: Unlock based on events, not just time
4. **Gift Forwarding**: Allow recipients to re-gift unclaimed gifts
5. **Gift Marketplace**: Trade or sell rights to unclaimed future gifts
6. **Multi-Signature Gifts**: Require multiple parties to unlock
7. **Charitable Donations**: Unclaimed gifts auto-donate after expiry

## License

This contract is provided as-is for demonstration purposes.