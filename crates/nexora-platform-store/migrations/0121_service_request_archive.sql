ALTER TABLE service_requests
ADD COLUMN archived boolean NOT NULL DEFAULT false;

CREATE INDEX service_request_active_page
ON service_requests(requester_id,created_at DESC,id)
WHERE NOT archived;
