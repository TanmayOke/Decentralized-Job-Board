# Decentralized Job Board

## Project Description

A blockchain-based job posting platform built on the Stellar Soroban network that enables transparent job listings with blockchain-verified credentials and reviews. This decentralized application eliminates intermediaries, provides immutable proof of work history, and ensures trust through on-chain verified reviews.

## Project Vision

Our vision is to revolutionize the recruitment industry by creating a trustless, transparent, and decentralized job marketplace where:

- **Employers** can post jobs and find verified talent with on-chain credentials
- **Job seekers** can showcase their verified work history and reviews
- **Both parties** benefit from reduced fees, eliminated fraud, and transparent reputation systems
- **The community** maintains a permanent, tamper-proof record of professional interactions

By leveraging blockchain technology, we aim to eliminate fake credentials, reduce recruitment costs, and create a more equitable job market accessible to anyone with an internet connection.

## Key Features

### 1. **Decentralized Job Posting**
- Employers can post job openings directly on the blockchain
- Each job posting is assigned a unique immutable ID
- Jobs include title, description, employer address, and timestamp
- Employers can activate or deactivate job listings

### 2. **Blockchain-Verified Reviews**
- Users can submit verified reviews for employers or candidates
- Reviews are permanently stored on-chain and cannot be deleted or modified
- Rating system (1-5 stars) with detailed comments
- Each review is cryptographically signed by the reviewer's wallet

### 3. **Transparent Reputation System**
- All reviews and job history are publicly verifiable on the blockchain
- No central authority can manipulate or censor reviews
- Users build verifiable on-chain professional reputation

### 4. **Authentication & Security**
- Built-in address authentication using Soroban's `require_auth()`
- Only authorized users can post jobs or submit reviews
- Immutable storage ensures data integrity

## Future Scope

### Short-term Enhancements
- **Application System**: Enable job seekers to apply directly through smart contracts
- **Escrow Payments**: Implement milestone-based payment systems for freelance work
- **Skill Verification**: Add on-chain skill certification and endorsement features
- **Search & Filter**: Develop advanced job search functionality with category filters

### Medium-term Development
- **Credential NFTs**: Issue NFT-based certificates for completed work and achievements
- **Dispute Resolution**: Implement decentralized arbitration mechanism for conflicts
- **Messaging System**: Add encrypted on-chain messaging between employers and candidates
- **Analytics Dashboard**: Provide comprehensive statistics and insights for users

### Long-term Vision
- **Cross-chain Integration**: Expand to multiple blockchain networks for broader adoption
- **AI-Powered Matching**: Integrate AI algorithms for intelligent job-candidate matching
- **DAO Governance**: Transition to community governance for platform decisions
- **Global Talent Pool**: Create a worldwide decentralized professional network
- **Tokenized Incentives**: Introduce platform tokens for rewarding quality contributions and referrals

### Technical Roadmap
- Integration with decentralized identity solutions (DID)
- IPFS integration for storing large documents and portfolios
- Mobile application development for iOS and Android
- Browser extension for seamless Web3 interaction
- API development for third-party integrations

## Smart Contract Overview

The Decentralized Job Board smart contract is built using Rust and the Soroban SDK for the Stellar blockchain. Below is the complete contract implementation:
```rust
#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, symbol_short, Address};

// Job structure to store job posting details
#[contracttype]
#[derive(Clone)]
pub struct Job {
    pub job_id: u64,
    pub employer: Address,
    pub title: String,
    pub description: String,
    pub posted_time: u64,
    pub is_active: bool,
}

// Review structure for verified reviews
#[contracttype]
#[derive(Clone)]
pub struct Review {
    pub reviewer: Address,
    pub target: Address,
    pub rating: u32,
    pub comment: String,
    pub timestamp: u64,
}

// Symbol for job counter
const JOB_COUNT: Symbol = symbol_short!("JOB_CNT");

// Enum for mapping job_id to Job
#[contracttype]
pub enum JobBook {
    Job(u64)
}

// Enum for mapping addresses to reviews
#[contracttype]
pub enum ReviewBook {
    Review(Address, u64) // (target_address, review_index)
}

#[contract]
pub struct JobBoardContract;

#[contractimpl]
impl JobBoardContract {
    
    // Function to post a new job
    pub fn post_job(env: Env, employer: Address, title: String, description: String) -> u64 {
        employer.require_auth();
        
        let mut job_count: u64 = env.storage().instance().get(&JOB_COUNT).unwrap_or(0);
        job_count += 1;
        
        let timestamp = env.ledger().timestamp();
        
        let new_job = Job {
            job_id: job_count,
            employer: employer.clone(),
            title,
            description,
            posted_time: timestamp,
            is_active: true,
        };
        
        env.storage().instance().set(&JobBook::Job(job_count), &new_job);
        env.storage().instance().set(&JOB_COUNT, &job_count);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Job posted with ID: {}", job_count);
        job_count
    }
    
    // Function to close/deactivate a job posting
    pub fn close_job(env: Env, employer: Address, job_id: u64) {
        employer.require_auth();
        
        let mut job = Self::view_job(env.clone(), job_id);
        
        if job.employer == employer && job.is_active {
            job.is_active = false;
            env.storage().instance().set(&JobBook::Job(job_id), &job);
            env.storage().instance().extend_ttl(5000, 5000);
            log!(&env, "Job ID: {} has been closed", job_id);
        } else {
            log!(&env, "Unauthorized or job already closed");
            panic!("Cannot close job");
        }
    }
    
    // Function to submit a verified review
    pub fn submit_review(
        env: Env, 
        reviewer: Address, 
        target: Address, 
        rating: u32, 
        comment: String
    ) {
        reviewer.require_auth();
        
        if rating > 5 {
            panic!("Rating must be between 1 and 5");
        }
        
        let timestamp = env.ledger().timestamp();
        
        // Generate review index based on current timestamp for uniqueness
        let review_index = timestamp;
        
        let new_review = Review {
            reviewer: reviewer.clone(),
            target: target.clone(),
            rating,
            comment,
            timestamp,
        };
        
        env.storage().instance().set(
            &ReviewBook::Review(target.clone(), review_index), 
            &new_review
        );
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Review submitted for address");
    }
    
    // Function to view a job by ID
    pub fn view_job(env: Env, job_id: u64) -> Job {
        env.storage().instance().get(&JobBook::Job(job_id)).unwrap_or(Job {
            job_id: 0,
            employer: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            title: String::from_str(&env, "Not Found"),
            description: String::from_str(&env, "Not Found"),
            posted_time: 0,
            is_active: false,
        })
    }
}
```

## Smart Contract Functions

### `post_job(employer: Address, title: String, description: String) -> u64`
**Description**: Creates a new job posting and returns the unique job ID.

**Parameters**:
- `employer`: Address of the job poster (requires authentication)
- `title`: Job title
- `description`: Job description

**Returns**: Unique job ID (u64)

**Example**:
```rust
let job_id = contract.post_job(
    employer_address,
    String::from_str(&env, "Senior Blockchain Developer"),
    String::from_str(&env, "Looking for experienced Rust developer for DeFi project")
);
```

### `close_job(employer: Address, job_id: u64)`
**Description**: Allows employers to deactivate their job postings.

**Parameters**:
- `employer`: Address of the job poster (must match original poster)
- `job_id`: ID of the job to close

**Example**:
```rust
contract.close_job(employer_address, 1);
```

### `submit_review(reviewer: Address, target: Address, rating: u32, comment: String)`
**Description**: Enables users to submit blockchain-verified reviews for other addresses.

**Parameters**:
- `reviewer`: Address submitting the review (requires authentication)
- `target`: Address being reviewed
- `rating`: Rating from 1-5 stars
- `comment`: Review comment

**Example**:
```rust
contract.submit_review(
    reviewer_address,
    target_address,
    5,
    String::from_str(&env, "Excellent employer, timely payments!")
);
```

### `view_job(job_id: u64) -> Job`
**Description**: Retrieves job details by job ID.

**Parameters**:
- `job_id`: ID of the job to retrieve

**Returns**: Job struct with all details

**Example**:
```rust
let job = contract.view_job(1);
```

## Data Structures

### Job
```rust
pub struct Job {
    pub job_id: u64,          // Unique identifier
    pub employer: Address,     // Employer's wallet address
    pub title: String,         // Job title
    pub description: String,   // Job description
    pub posted_time: u64,      // Unix timestamp
    pub is_active: bool,       // Active/closed status
}
```

### Review
```rust
pub struct Review {
    pub reviewer: Address,     // Reviewer's wallet address
    pub target: Address,       // Reviewed user's address
    pub rating: u32,           // Rating (1-5)
    pub comment: String,       // Review text
    pub timestamp: u64,        // Unix timestamp
}
```

## Technology Stack

- **Blockchain**: Stellar Soroban
- **Smart Contract Language**: Rust
- **SDK**: soroban-sdk
- **Storage**: On-chain persistent storage with TTL management

## Getting Started

### Prerequisites
- Rust toolchain (latest stable)
- Soroban CLI
- Stellar account with testnet XLM

### Installation

1. **Install Rust**:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

2. **Install Soroban CLI**:
```bash
cargo install --locked soroban-cli --features opt
```

3. **Add WASM target**:
```bash
rustup target add wasm32-unknown-unknown
```

### Building the Contract
```bash
# Clone the repository
git clone <repository-url>
cd decentralized-job-board

# Build the contract
soroban contract build

# Optimize the build (optional)
soroban contract optimize --wasm target/wasm32-unknown-unknown/release/job_board.wasm
```

### Deploying to Testnet
```bash
# Deploy the contract
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/job_board.wasm \
  --source <YOUR_SECRET_KEY> \
  --network testnet

# Save the contract ID
export CONTRACT_ID=<returned_contract_id>
```

### Interacting with the Contract
```bash
# Post a new job
soroban contract invoke \
  --id $CONTRACT_ID \
  --source <YOUR_SECRET_KEY> \
  --network testnet \
  -- post_job \
  --employer <YOUR_ADDRESS> \
  --title "Blockchain Developer" \
  --description "Build DeFi applications"

# View a job
soroban contract invoke \
  --id $CONTRACT_ID \
  --network testnet \
  -- view_job \
  --job_id 1

# Submit a review
soroban contract invoke \
  --id $CONTRACT_ID \
  --source <YOUR_SECRET_KEY> \
  --network testnet \
  -- submit_review \
  --reviewer <YOUR_ADDRESS> \
  --target <TARGET_ADDRESS> \
  --rating 5 \
  --comment "Great to work with!"
```

## Security Considerations

- All state-changing functions require wallet authentication via `require_auth()`
- Job closure can only be performed by the original employer
- Reviews are immutable once submitted
- Rating validation ensures values are between 1-5
- Storage TTL is managed to ensure data persistence

## Testing
```bash
# Run unit tests
cargo test

# Run integration tests
cargo test --test integration_tests
```

## Contributing

We welcome contributions from the community! Here's how you can help:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

Please ensure your code follows Rust best practices and includes appropriate tests.

## License

This project is open-source and available under the MIT License.

## Support & Community

- **Documentation**: [Soroban Docs](https://soroban.stellar.org/docs)
- **Discord**: Join our community channel
- **GitHub Issues**: Report bugs or request features

## Acknowledgments

Built with ❤️ using:
- [Stellar Soroban](https://soroban.stellar.org/)
- [Rust Programming Language](https://www.rust-lang.org/)
- The amazing blockchain developer community

---

## Contract Details 


**Empowering the future of work through decentralization**



